# R7 evidence — build 19ad5f6 (tag demo-vq-4)

Rendered 2026-12-04 02:49–03:08 UTC (file times) on commit
`19ad5f62c48ff6b4cdd313467f805d759b7a5983` (content3 e2489f1 + core4 83789f0,
19ad5f6 on main 0d74735) by the integrator (chat-17), with
`python3 docs/reports/engine-delivery/r7-evidence/make_evidence.py docs/reports/engine-delivery/r7-evidence/out`
after `cargo build --workspace --release --locked`. The first run stopped at
the second consecutive tile (an ffmpeg option bug: `-frames:v 6` asked for six
tile images in one file). The script was fixed (`-frames:v 1 -update 1`, step
moved into `tiles_and_diffs()`) and only that step was rerun on the same raw
frames; `views.json` was rebuilt from the script's tables and the sequences'
`sequence.json`. Command logs `out/commands.log` and `out/commands-tiles.log`
are ignored by `*.log` and kept locally.

All images are the desktop's own glyph pixels of the CharacterFrame
(`omni-desktop --dump-png` / `--dump-sequence`), not retouched. Close-ups are
content's named views (`assets/scenes/views/*.views.json`) rendered with
`assets/scenes/views/render.py`; its per-view scene JSON was moved to
`.local/integ/r7-views-json/` (not committed). Contact sheets are ffmpeg tiles
of 12 evenly spaced frames at half size. `consecutive-*.png` are 2×3 tiles of
six consecutive raw frames (`.local/integ/seq-r7/<seq>/frame_NNNNNN.png`,
1200×960 each, unscaled), read left-to-right, top-to-bottom. The `.mp4` files
(every frame, 60 fps, yuv420p crf 20) soften one-cell colour; the PNG frames are
the primary evidence.

Common settings: yaw 45°, pitch 35.264°, char_aspect 2, fixed step 1/60 s, one
step per frame. Seeds: lantern-lane 1203, hill-corner 4401. Stills: grid
240×96, 2640×2036 px. Sequences: grid 240×96, font 8 px, 1200×960 px,
`render_truncated` false. Named house/square views: 1440×1152 px; character
views: grid 120×60, 720×720 px.

| File | Scene | Camera | Frame / steps | Opened | What it shows |
|---|---|---|---|---|---|
| `out/full-lantern-lane.png` | lantern-lane | scene default | 120 | yes | ground fills the frame (no black margins); slate roof rows with eave and a lit dormer; arched window surrounds; path with dark curbs and ground patches; terrace, trees, lamps, walker |
| `out/lamp-on.png` | lantern-lane | default | 120 | byte-identical to `full-lantern-lane.png` (`cmp`) | door lamp on |
| `out/full-hill-corner.png` | hill-corner | default | 120 | no (generated, not opened) | second layout |
| `out/lamp-off.png`, `out/lamp-blocked.png` | lantern-lane-lamp-off / -blocked | default | 120 | no | lamp off / blocked |
| `out/views-lantern-lane/house-f121.png` | lantern-lane | view `house` | 121 | yes | whole house: chimney, slate roof with eave and dormer, arched lit windows, planters, door lamp |
| `out/views-lantern-lane/character-f90.png` | lantern-lane | view `character` (follow wanderer, zoom 44) | 90 | yes | walker: pale hat rim, red coat, staff, blue legs, warm lantern |
| `out/views-lantern-lane/lamp-door-f90.png`, `terrace-f121.png`, `full-f121.png` | lantern-lane | views `lamp-door`, `terrace`, `full` | 90 / 121 / 121 | no | door lamp pool; terrace; default |
| `out/views-hill-corner/lamplighter-f121.png` | hill-corner | view `lamplighter` (follow, zoom 44) | 121 | yes | lamplighter: hat with pale blue rim and grey fill (no longer a black disc, R6-4), blue coat, raised lantern, staff, on the lit path |
| `out/views-hill-corner/square-f121.png` | hill-corner | view `square` | 121 | yes | both characters in the warm square pool; both hats read as hats with rims; lit house walls, lamp posts |
| `out/views-hill-corner/houses-f121.png`, `full-f121.png` | hill-corner | views `houses`, `full` | 121 | no | both houses; default |
| `out/dense-lantern-lane.mp4`, `-sheet.png` | lantern-lane | default, then script | 720 frames (12 s), every frame; `wait 240`, 60× `pan 1,0; wait 1`, 30× `pan 0,1; wait 1`, 90× `zoom 1.005; wait 1`, 90× `zoom 0.995; wait 1`, `wait 30`, `reset` | decoded frames viewed (tiles); sheet and mp4 not opened | see `out/frame-diffs.tsv` and the table below |
| `out/consecutive-pany-310-315.png` | lantern-lane | pan y | 310–315 | yes | scene steps one row per frame; static surfaces keep their glyphs |
| `out/consecutive-zoomin-400-405.png` | lantern-lane | zoom in | 400–405 | yes | small, even scale steps; lamp posts and the walker keep their width |
| `out/consecutive-walk-100-105.png`, `consecutive-panx-270-275.png`, `consecutive-zoomout-460-465.png` | lantern-lane | static / pan x / zoom out | as named | no | walker gait; pan x; zoom out |
| `out/dense-character-close.mp4`, `-sheet.png`, `consecutive-close-60-65.png` | lantern-lane | target 6.9,6.4,1.3 zoom 30 (`lamp-door`) | 180 frames (3 s), every frame | no | gait through the lamp pool |
| `out/frame-diffs.tsv` | both sequences | — | every frame | read | glyph cells changed vs the previous frame |
| `bindings-19ad5f6/` | hill-corner, lantern-lane, -lamp-off, -lamp-blocked, spatial-test, v2-uses fixture lantern | parity scenario | 60 steps per stage | read | `run.txt` (02:35:48 UTC): C++ `build.sh` exit 0, 14460 checks, 0 failures; every scene "all N files identical in Rust, C++ and Python" (21 each, spatial-test 15); Python 33 tests OK. hill-corner controlled `ids [36]` |

## Continuous sequence: changed glyph cells per frame (240×96 = 23040 cells)

From `out/frame-diffs.tsv`. "After undoing the shift" compares each pan frame
with the previous frame moved by one cell (best of the four directions).

| Phase | Frames | Changed vs previous (min / median / max) | After undoing the shift (min / median / max) |
|---|---|---|---|
| static (walker) | 2–240 | 6 / 36 / 273 | — |
| pan x | 241–300 | 3886 / 4327 / 4553 | 7 / 36 / 237 |
| pan y | 301–330 | 6718 / 6909 / 7017 | 17 / 36 / 221 |
| zoom in | 331–420 | 1465 / 1695 / 2124 | — |
| zoom out | 421–510 | 1544 / 1671 / 1866 | — |
| hold | 511–540 | 16 / 31 / 213 | — |
| reset | 541 | 18007 | — |

Every frame from 241 to 541 is a camera step. Pan y now leaves the same
residue as pan x (median 36, the walker), against 152 in the R6 review (R6-3).

## set_input alone on hill-corner
`omni-cli render assets/scenes/hill-corner.json --steps 60` with and without
`--move 1,0,0` differ in **518** glyph cells (same method as R6's 486 at
e1c13b9). The Python `moved.txt` from parity3 is byte-identical to the
`--move` render. `start -> moved` in `effects-hill-corner.txt` is 1861; it
also counts the waypoint walker.

Not committed (bulky, reproducible): full parity dirs `.local/integ/r7-bindings-full/`,
raw sequence frames `.local/integ/seq-r7/`, per-view JSON `.local/integ/r7-views-json/`,
move renders `.local/integ/r7-move/`.

Comparison with demo-vq-3: `r5-evidence/out/full-lantern-lane.png` had black
margins round a diamond of ground, a uniform roof field and hats that read as
black discs (R6-4). F2 (reference comparison) stays with the supervisor; mp4
playback is left to the supervisor; performance NOT MEASURED.
