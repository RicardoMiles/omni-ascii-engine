#!/bin/sh
# Renders the Case A evidence for content11 into OUT (before/ or after/):
# every named view of both scenes (PNG + text + JSON) and tick-120 JSON
# frames for fig_stats.py. Run from the repo root after
# `cargo build --release -p omni-cli -p omni-desktop`.
set -e
OUT=$1
for s in lantern-lane hill-corner; do
  mkdir -p "$OUT/$s"
  python3 assets/scenes/views/render.py assets/scenes/views/$s.views.json "$OUT/$s" >/dev/null
  ./target/release/omni-cli render assets/scenes/$s.json --steps 120 --format json --out "$OUT/$s/f120.json"
done
D=docs/reports/engine-delivery/content11
python3 $D/fig_stats.py assets/scenes/lantern-lane.json "$OUT/lantern-lane/f120.json" "$OUT/lantern-lane/character.json"
python3 $D/fig_stats.py assets/scenes/hill-corner.json "$OUT/hill-corner/f120.json" "$OUT/hill-corner/lamplighter.json"
