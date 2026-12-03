#!/usr/bin/env bash
# Builds a double-clickable macOS app for the desktop viewer.
#
#   scripts/bundle-macos.sh [default-scene.json]
#
# Output: target/macos/Omni ASCII Engine.app (not committed). Contents/MacOS/
# omni-desktop is the real release Mach-O named by CFBundleExecutable (no
# wrapper script). With no arguments the app opens
# Contents/Resources/assets/scenes/default.json (default: courtyard.json).
# Fails if any bundled scene `uses` a library missing from the bundle.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
scene="${1:-$root/assets/scenes/courtyard.json}"
bundle_id="dev.omni-ascii-engine.desktop"
app="$root/target/macos/Omni ASCII Engine.app"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n1)"

[ "$(uname -s)" = Darwin ] || { echo "bundle-macos.sh: macOS only" >&2; exit 1; }
[ -f "$scene" ] || { echo "bundle-macos.sh: no scene $scene" >&2; exit 1; }

cargo build --manifest-path "$root/Cargo.toml" -p omni-desktop --release --locked

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$root/target/release/omni-desktop" "$app/Contents/MacOS/omni-desktop"
# Resources/assets mirrors the repo's assets/ tree (scenes, models, fonts),
# so `uses` paths relative to each scene resolve unchanged. Generator
# sources (gen/) are not runtime data. The font is also compiled into the
# binary; its licence ships with it.
rsync -a --exclude 'gen/' "$root/assets/" "$app/Contents/Resources/assets/"
cp "$scene" "$app/Contents/Resources/assets/scenes/default.json"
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

cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleExecutable</key><string>omni-desktop</string>
  <key>CFBundleIdentifier</key><string>$bundle_id</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleName</key><string>Omni ASCII Engine</string>
  <key>CFBundleDisplayName</key><string>Omni ASCII Engine</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSPrincipalClass</key><string>NSApplication</string>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null

# Ad-hoc signature over the whole bundle, so the OS ties the identifier to it.
codesign --force --sign - "$app"
echo "$app"
echo "bundle id: $bundle_id"
