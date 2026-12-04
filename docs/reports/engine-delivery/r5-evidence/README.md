# R5 evidence — build e1c13b9 (tag demo-vq-3)

Rendered 2026-12-04 00:35–00:49 UTC (file times) on commit
`e1c13b9ff82e8f9aff0b80e10af5ff9c1ea9c024` (core3 + content2 merged) by the
integrator (chat-17), with
`python3 docs/reports/engine-delivery/r5-evidence/make_evidence.py docs/reports/engine-delivery/r5-evidence/out`
after `cargo build --workspace --release --locked`. Commands and output went to
`out/commands.log` (ignored by `*.log`, kept locally, not committed, as in R3);
parameters are in `out/views.json`.

All images are the desktop's own glyph pixels of the CharacterFrame
(`omni-desktop --dump-png` / `--dump-sequence`), not retouched. Close-ups are
content's named views (`assets/scenes/views/*.views.json`) rendered with
content's `assets/scenes/views/render.py`; the per-view scene JSON it writes
was moved to `.local/integ/r5-views-json/` (not committed). Contact sheets
(`*-sheet.png`) are ffmpeg tiles of 12 evenly spaced frames at half size; the
`.mp4` files encode every frame at 60 fps. `consecutive-*.png` are 2×3 tiles
of six consecutive raw sequence frames (`.local/integ/seq/<seq>/frame_NNNNNN.png`,
1200×960 each, unscaled), read left-to-right, top-to-bottom.

Common settings: yaw 45°, pitch 35.264°, char_aspect 2, fixed step 1/60 s,
one step per frame. Seeds: lantern-lane 1203, hill-corner 4401. Stills: scene
grid 240×96, 2640×2036 px. Sequences: grid 240×96, font 8 px, 1200×960 px.
Named character views: grid 120×60, 720×720 px.

| File | Scene | Camera | Frame / steps | Opened | What it shows |
|---|---|---|---|---|---|
| `out/full-lantern-lane.png` | lantern-lane | scene default | 120 | yes | whole house uncropped: roof with blue moon rim, warm windows, terrace with rail, planters, door lamp pool on the path, walker; no `@` glyphs |
| `out/full-hill-corner.png` | hill-corner | default | 120 | yes | second layout from the same assets: two houses, wedge pines, square lamp pool, walker and lamplighter |
| `out/lamp-on.png` | lantern-lane | default | 120 | not opened as its own file; byte-identical to `full-lantern-lane.png` (sha256 b2071e09…), which was opened | door lamp on (same render as the full view) |
| `out/lamp-off.png` | lantern-lane-lamp-off | default | 120 | yes | pool round the door lamp gone |
| `out/lamp-blocked.png` | lantern-lane-lamp-blocked | default | 120 | no | pool cut by the blocker |
| `out/views-lantern-lane/full-f121.png` | lantern-lane | view `full` | 121 | no | same as scene default |
| `out/views-lantern-lane/house-f121.png` | lantern-lane | view `house` (5.5,9.5,3.14 zoom 20.5) | 121 | yes | whole house: roof, chimney, arched windows, planters, door |
| `out/views-lantern-lane/lamp-door-f90.png` | lantern-lane | view `lamp-door` (6.9,6.4,1.3 zoom 30) | 90 | yes | door lamp, its pool on the path and the lit door wall, walker in the pool |
| `out/views-lantern-lane/terrace-f121.png` | lantern-lane | view `terrace` (10.4,7.6,1.2 zoom 34) | 121 | yes | terrace rails, crates, bush |
| `out/views-lantern-lane/character-f90.png` | lantern-lane | view `character` (follow wanderer, zoom 44) | 90 | yes | walker: hat, red coat, staff, blue legs, lantern glowing warm at the hip |
| `out/views-hill-corner/full-f121.png` | hill-corner | view `full` | 121 | no | same as scene default |
| `out/views-hill-corner/houses-f121.png` | hill-corner | view `houses` (8.06,7.96,3.13 zoom 14.6) | 121 | yes | both houses round the square |
| `out/views-hill-corner/square-f121.png` | hill-corner | view `square` (6.4,6.4,1.2 zoom 28) | 121 | no | square lamp pool with both characters |
| `out/views-hill-corner/lamplighter-f121.png` | hill-corner | view `lamplighter` (follow lamplighter, zoom 44) | 121 | yes | controlled character: blue coat, raised lantern, staff, on the lit path |
| `out/dense-lantern-lane.mp4`, `-sheet.png` | lantern-lane | default, then script | 720 frames (12 s), every frame; `wait 240`, 60× `pan 1,0; wait 1`, 30× `pan 0,1; wait 1`, 90× `zoom 1.005; wait 1`, 90× `zoom 0.995; wait 1`, `wait 30`, `reset` | decoded frames viewed (sheet, consecutive tiles); mp4 playback left to the supervisor | walker loop, then one camera step per frame. Frame diffs: the camera changes every frame from 241 to 541; a zoom step changes about 1,600 cells. `render_truncated` false |
| `out/consecutive-walk-100-105.png` | lantern-lane | default | frames 100–105 | yes | walker pose changes frame to frame, static scene |
| `out/consecutive-pan-300-305.png` | lantern-lane | pan steps | frames 300–305 | yes | scene shifts one cell per frame, no glyph reshuffle on static surfaces seen |
| `out/consecutive-zoom-400-405.png` | lantern-lane | zoom steps | frames 400–405 | yes | small, even scale steps |
| `out/dense-character-close.mp4`, `-sheet.png` | lantern-lane | target 6.9,6.4,1.3 zoom 30 (`lamp-door`) | 180 frames (3 s), every frame | sheet yes, mp4 not played | gait through the lamp pool |
| `bindings-e1c13b9/` | hill-corner, lantern-lane, -lamp-off, -lamp-blocked, spatial-test, v2-uses fixture lantern | parity scenario | 60 steps per stage | logs read | `run.txt`: C++ `build.sh` exit 0 (14460 checks, 0 failures), every scene "all N files identical in Rust, C++ and Python", Python 33 tests OK. `effects-hill-corner.txt`: `ids [25]` (lamplighter) and set_input `start -> moved: 1875` changed cells, closing R4 F6-1. The 1875 includes the waypoint walker; set_input alone (same tick, move vs no move) changes 486 cells (R6 review R6-5) |

Not committed (bulky, reproducible): full parity output dirs in
`.local/integ/r5-bindings-full/`, per-view scene JSON in
`.local/integ/r5-views-json/`, raw sequence frames in `.local/integ/seq/`.

Viewing method: PNGs, contact sheets and consecutive tiles opened as images by
the integrator: decoded frames viewed. The mp4s (yuv420p, crf 20) were not
played in a player; playback is left to the supervisor (R6-6). PNG frames are
the primary evidence. Comparison with demo-vq-2:
`r3-evidence/out/full-lantern-lane.png` (cropped house, `@`-heavy walls, plants
and lamp) and `close-character-f1.png` were reopened next to the R5 files. F2
(reference comparison) stays with the supervisor; performance NOT MEASURED.
