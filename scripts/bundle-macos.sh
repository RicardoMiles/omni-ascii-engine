#!/usr/bin/env bash
# Builds a double-clickable macOS app for the desktop viewer.
#
#   scripts/bundle-macos.sh [--bundle-id ID] [--name NAME] [--pose-script FILE]
#                           [default-scene.json]
#
# Each build gets its own identity, so several bundles can coexist without
# LaunchServices or UI automation picking an older one:
#   bundle id  default dev.omni-ascii-engine.<scene>.g<short sha>[-dirty]
#   name       default "Omni <scene> <short sha>[-dirty]"
# Output: <target>/macos/<name>.app (not committed); <target> is
# $CARGO_TARGET_DIR or ./target. Contents/MacOS/omni-desktop is the real
# release Mach-O named by CFBundleExecutable (no wrapper script). With no
# arguments the app opens Contents/Resources/assets/scenes/default.json
# (default scene: courtyard.json). Fails if any bundled scene `uses` a
# library missing from the bundle. --pose-script copies an
# `omni-pose-targets 1` file to Resources/assets/scenes/default.targets; the
# app then replays it on the default scene (omni-desktop --pose-script). The
# bundle is ad-hoc signed with its bundle id and registered with LaunchServices.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
bundle_id=""
name=""
scene=""
poses=""
while [ $# -gt 0 ]; do
  case "$1" in
    --bundle-id) bundle_id="${2:?--bundle-id needs a value}"; shift 2 ;;
    --name) name="${2:?--name needs a value}"; shift 2 ;;
    --pose-script) poses="${2:?--pose-script needs a value}"; shift 2 ;;
    -h|--help) sed -n '2,19p' "$0"; exit 0 ;;
    -*) echo "bundle-macos.sh: unknown option $1" >&2; exit 2 ;;
    *)
      [ -z "$scene" ] || { echo "bundle-macos.sh: one scene only" >&2; exit 2; }
      scene="$1"; shift ;;
  esac
done
scene="${scene:-$root/assets/scenes/courtyard.json}"

[ "$(uname -s)" = Darwin ] || { echo "bundle-macos.sh: macOS only" >&2; exit 1; }
[ -f "$scene" ] || { echo "bundle-macos.sh: no scene $scene" >&2; exit 1; }
[ -z "$poses" ] || [ -f "$poses" ] || { echo "bundle-macos.sh: no pose script $poses" >&2; exit 1; }

stem="$(basename "$scene" .json)"
stem="${stem//[^A-Za-z0-9-]/-}"
rev="$(cd "$root" && git rev-parse --short HEAD 2>/dev/null || echo nogit)"
if ! (cd "$root" && git diff --quiet HEAD -- crates assets scripts 2>/dev/null); then
  rev="$rev-dirty"
fi
bundle_id="${bundle_id:-dev.omni-ascii-engine.$stem.g$rev}"
name="${name:-Omni $stem $rev}"
# Bundle ids: letters, digits, '-' and '.' only.
if ! [[ "$bundle_id" =~ ^[A-Za-z0-9.-]+$ ]]; then
  echo "bundle-macos.sh: bad bundle id $bundle_id" >&2; exit 2
fi
case "$name" in */*|.*|"") echo "bundle-macos.sh: bad name $name" >&2; exit 2 ;; esac

target="${CARGO_TARGET_DIR:-$root/target}"
app="$target/macos/$name.app"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n1)"

cargo build --manifest-path "$root/Cargo.toml" -p omni-desktop --release --locked

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$target/release/omni-desktop" "$app/Contents/MacOS/omni-desktop"
# Resources/assets mirrors the repo's assets/ tree (scenes, models, fonts),
# so `uses` paths relative to each scene resolve unchanged. Generator
# sources (gen/) are not runtime data. The font is also compiled into the
# binary; its licence ships with it.
rsync -a --exclude 'gen/' "$root/assets/" "$app/Contents/Resources/assets/"
cp "$scene" "$app/Contents/Resources/assets/scenes/default.json"
if [ -n "$poses" ]; then
  cp "$poses" "$app/Contents/Resources/assets/scenes/default.targets"
fi
cp "$root/THIRD_PARTY_NOTICES.md" "$app/Contents/Resources/"

# Every bundled scene's `uses` target must be in the bundle.
missing=0
while IFS= read -r -d '' s; do
  i=0
  while rel="$(plutil -extract "uses.$i" raw -o - "$s" 2>/dev/null)"; do
    if [ ! -f "$(dirname "$s")/$rel" ]; then
      echo "bundle-macos.sh: ${s#"$app"/} uses missing $rel" >&2
      missing=1
    fi
    i=$((i + 1))
  done
done < <(find "$app/Contents/Resources/assets/scenes" -name '*.json' -print0)
[ "$missing" = 0 ] || { echo "bundle-macos.sh: bundle incomplete" >&2; exit 1; }

# A regular foreground app: Dock icon, menu bar, activates on launch
# (LSUIElement/LSBackgroundOnly false), principal class NSApplication.
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleExecutable</key><string>omni-desktop</string>
  <key>CFBundleIdentifier</key><string>$bundle_id</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>$name</string>
  <key>CFBundleDisplayName</key><string>$name</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSUIElement</key><false/>
  <key>LSBackgroundOnly</key><false/>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null

# Ad-hoc sign the bundle (seals Info.plist and resources) with the bundle id
# as the code identifier, then check the seal.
codesign --force --sign - --identifier "$bundle_id" "$app"
codesign --verify --strict "$app"
# Register this bundle so `open -b <id>` and automation resolve to it.
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$app"
echo "$app"
echo "bundle id: $bundle_id"
