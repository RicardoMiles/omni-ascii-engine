# V6 evidence — window fit, DPI, pan/zoom/reset

Build: `wt/vq-display` at `bdbccd2`, `cargo build --workspace --release --locked`.
Machine: Apple M2 Pro, macOS 26.6 (25G72). Recorded 2026-12-03 ~21:25 UTC.
Scenes: unchanged round-1 scenes `assets/scenes/courtyard.json` and
`assets/scenes/spatial-test.json` (grid 160x90, char_aspect 2.0). Seeds from the scene files.

## What changed

The viewer used to draw the grid from the top-left at a fixed cell size, so a
window smaller than the grid (for example one the OS clamped) cut off the bottom
rows. Now every redraw fits the whole grid into the window. It picks the largest
whole-pixel cell (width = real font advance, height = width x char_aspect) that
fits, and centres it with background-coloured margins. Resized and
ScaleFactorChanged trigger a refit. The minimum window size is the grid at
3 px cells. Camera and world coordinates do not depend on window size.

## Window runs (real winit window, scripted input)

Command per size and scene (one 1/60 s step per frame, lockstep):

```
target/release/omni-desktop assets/scenes/<scene>.json --window-size <WxH> \
  --input-script "dump <scene>-<WxH>-start.png; pan 8,3; zoom 1.6; wait 5; dump <scene>-<WxH>-panzoom.png; reset; wait 2; dump <scene>-<WxH>-reset.png; quit"
```

| window (logical) | scale | surface px | cell px | grid origin | files |
|---|---|---|---|---|---|
| 1280x800 | 2 | 2560x1600 | 8x16 | (640,80) | `courtyard-1280x800-*.png`, `spatial-test-1280x800-*.png` |
| 900x1000 | 2 | 1800x2000 | 11x22 | (20,10) | `courtyard-900x1000-*.png`, `spatial-test-900x1000-*.png` |

The values come from the stderr logs (`*.log`) of each run. The PNGs are the exact
buffer handed to softbuffer. At 1280x800 the grid is 1280x1440 px, centred with
640 px side margins (pillarbox). At 900x1000 it is 1760x1980 px with 20/10 px
margins. In both, all 160x90 cells are inside the window, so the full target
viewport is visible.

Viewed: the `-start` and `-panzoom` images. `-panzoom` shows the scene panned and
zoomed 1.6x, still inside the same centred grid. At 1280x800, `courtyard -reset` has
the same byte size as `-start` (64029). At 900x1000 they differ by 3 bytes, and on
spatial-test by about 20 bytes, because movers advance between tick 1 and tick 10.

`os-window-courtyard-1280x800.png` is a real macOS `screencapture -x` of the live
window (no script, wall-clock pacing), cropped to the window. Nothing else from the
owner's desktop is kept. A blue dot from another app overlaps the top-left
corner, and the crop trims a few pixels on the right edge.

## Continuous output (for V5/V8)

`sequence-sample/` holds a headless 10 s run (600 frames, every 60th written):

```
target/release/omni-desktop assets/scenes/spatial-test.json --dump-sequence <dir> \
  --frames 600 --every 60 --font-px 8 \
  --input-script "wait 120; pan 6,2; wait 120; zoom 1.5; wait 120; reset"
```

Each frame has `frame_NNNNNN.png` (same blit as the window) and `frame_NNNNNN.txt`
(`CharacterFrame::to_text`), plus `sequence.json`. Frame N shows tick N. Two runs
with the same flags give byte-identical files (`tests/desktop_args.rs`,
`dump_sequence_is_headless_and_reproducible`).

## Not verified

- Real keyboard and mouse: verified by supervisor: pending. This worker ran pan,
  zoom and reset only through `--input-script`, which does not count as real input.
  The supervisor review goes to `docs/reports/engine-delivery/v6-supervisor-review.md`.
- Live drag-resize and moving the window between displays with different (supervisor: pending)
  scale factors: NOT exercised. Only the code path and the fit unit tests cover
  them. Both runs above used scale 2.
- Windows/Linux: not run.
- Performance: NOT MEASURED (this round does not measure it).
