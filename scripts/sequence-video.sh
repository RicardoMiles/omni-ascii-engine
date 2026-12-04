#!/usr/bin/env bash
# Dense motion evidence: every frame of a fixed-step run, then a playable clip.
#
#   scripts/sequence-video.sh <scene.json> <out-dir> [frames] [input-script] [font-px]
#
# Writes every frame (default 600 = 10 s at the 1/60 s fixed step) with
# omni-desktop --dump-sequence --every 1 into <out-dir>/frames/, then, if a
# local ffmpeg exists, encodes <out-dir>/sequence.mp4 at 60 fps, so one
# second of video is one second of simulation. Visual evidence only; nothing
# here is timed. Frames are reproducible from the same flags.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
scene="${1:?scene.json}"
out="${2:?out-dir}"
frames="${3:-600}"
script="${4:-}"
font_px="${5:-8}"

cargo build --manifest-path "$root/Cargo.toml" -p omni-desktop --release --locked
rm -rf "$out/frames"
mkdir -p "$out"
args=("$scene" --dump-sequence "$out/frames" --frames "$frames" --every 1 --font-px "$font_px")
[ -n "$script" ] && args+=(--input-script "$script")
"$root/target/release/omni-desktop" "${args[@]}"
cp "$out/frames/sequence.json" "$out/sequence.json"

if command -v ffmpeg >/dev/null; then
  ffmpeg -hide_banner -loglevel error -y -framerate 60 -i "$out/frames/frame_%06d.png" \
    -vf 'pad=ceil(iw/2)*2:ceil(ih/2)*2' -c:v libx264 -crf 18 -preset slow \
    -pix_fmt yuv420p -movflags +faststart "$out/sequence.mp4"
  echo "$out/sequence.mp4"
else
  echo "sequence-video.sh: ffmpeg not found; frames are in $out/frames" >&2
fi
