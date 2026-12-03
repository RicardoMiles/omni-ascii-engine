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

The values come from the stderr logs (`*.stderr.txt`) of each run. The PNGs are the exact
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

## macOS app bundle (for real-input testing)

`scripts/bundle-macos.sh [default-scene.json]` builds
`target/macos/Omni ASCII Engine.app` (not committed, about 2.5 MB):

- `Contents/MacOS/omni-desktop` is the release Mach-O itself (arm64), named by
  `CFBundleExecutable`. There is no wrapper script.
- Bundle id `dev.omni-ascii-engine.desktop`, ad-hoc signed over the whole bundle.
- `Contents/Resources/assets/` mirrors the repo's `assets/` (scenes, models, fonts;
  not `gen/`), so `uses` paths resolve as in the repo. With no arguments the
  binary opens `Resources/assets/scenes/default.json` (courtyard by default). The
  script fails if any bundled scene `uses` a file missing from the bundle.
- The desktop now loads scenes through `omni_scene::load_path`, which resolves `uses`.

Checked 2026-12-03 ~21:45 UTC from `cd /tmp` (outside the repo):
`open "<app>"` started pid 68823. `lsappinfo` reported
`CFBundleIdentifier=dev.omni-ascii-engine.desktop` and the bundle's Mach-O as the
executable path. The process was then stopped with `kill`. An earlier `open` showed
the courtyard window on screen; that screenshot was not kept because it showed
private windows. Running the Mach-O directly on the bundled `default.json` headless
loaded courtyard. No keyboard or mouse input was sent.

v2 `uses`: there is no v2 scene on main yet, and the v2 world builder
(`omni-scene/src/visual.rs`) is still `todo!()`. The fixture
`crates/omni-desktop/tests/fixtures/v2-uses/` (scene + `../models` library) is
ready. Its test is `#[ignore]` until wt/vq-content lands. A missing library
already gives a clean error (test `missing_uses_library_is_reported_not_a_panic`).
Loading v2 models: UNVERIFIED.

## Dense continuous output

`scripts/sequence-video.sh <scene> <out> [frames] [script] [font-px]` writes every
frame (`--every 1`) and encodes a 60 fps H.264 clip with the local ffmpeg. One second
of video is one second of simulation (1/60 s fixed step). No timing is measured.

| clip | frames | duration | size | frame-to-frame text changes |
|---|---|---|---|---|
| `dense-spatial-test/sequence.mp4` (script: wait 150; pan 6,2; wait 150; zoom 1.5; wait 150; reset) | 600 | 10.0 s | 276 KB | 276 of 599 |
| `dense-courtyard/sequence.mp4` (no script) | 600 | 10.0 s | 260 KB | 166 of 599 |

Each folder also has `sequence.json`, `contact-sheet.png` (12 frames, 50 apart, taken
from the encoded clip) and two adjacent text frames (300, 301). The raw PNG frames
(about 20 MB per run) are not committed. The script regenerates them byte for byte.
Encoding is yuv420p CRF 18, so glyph edges in the mp4 are a little soft. The PNGs are exact.
These are round-1 scenes: they show camera motion and moving boxes, not the
walking character (that scene is not on this branch yet).

## Not verified

- Real input, supervisor-observed (relayed by the conductor, 2026-12-03): "the app
  attached and showed courtyard; arrow-key pan, '=' zoom in twice, and R reset were
  observed passing via real UI input" on the native .app below. This worker sent no
  real input itself and only used `--input-script`.
- Mouse wheel zoom, window drag-resize and Esc quit: UNVERIFIED.
- Continuous video viewed by the supervisor: UNVERIFIED. This worker viewed only
  the contact sheets, not the full clips.
- The old courtyard look does not count toward F2 (visual quality).
- Live drag-resize and moving the window between displays with different (UNVERIFIED)
  scale factors: NOT exercised. Only the code path and the fit unit tests cover
  them. Both runs above used scale 2.
- Windows/Linux: not run.
- Performance: NOT MEASURED (this round does not measure it).
