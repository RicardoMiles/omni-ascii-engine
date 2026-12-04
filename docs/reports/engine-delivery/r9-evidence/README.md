# R9 evidence — build 16fd8c9 (tag demo-vq-5)

Rendered 2026-12-04 04:43–05:01 UTC (file times) on commit
`16fd8c926193baa48b320f835a2d66a49fb460c9` (content4 ec95aab + core5 74a202f,
16fd8c9, on main b528f29) by the integrator (chat-17), with
`PYTHONDONTWRITEBYTECODE=1 python3 docs/reports/engine-delivery/r9-evidence/make_evidence.py docs/reports/engine-delivery/r9-evidence/out`
after `cargo build --workspace --release --locked`. The script is the R7
script with the sequence directory renamed (`seq-r7` → `seq-r9`); it already
contains the R7 tile fix (`-frames:v 1 -update 1`). It ran once, without
errors. The command log `out/commands.log` is ignored by `*.log` and kept
locally.

All images are the desktop's own glyph pixels of the CharacterFrame
(`omni-desktop --dump-png` / `--dump-sequence`), not retouched. Close-ups are
content's named views (`assets/scenes/views/*.views.json`) rendered with
`assets/scenes/views/render.py`; its per-view scene JSON was moved to
`.local/integ/r9-views-json/` (not committed). Contact sheets are ffmpeg tiles
of 12 evenly spaced frames at half size. `consecutive-*.png` are 2×3 tiles of
six consecutive raw frames (`.local/integ/seq-r9/<seq>/frame_NNNNNN.png`,
1200×960 each, unscaled), read left-to-right, top-to-bottom. The `.mp4` files
(every frame, 60 fps, yuv420p crf 20) soften one-cell colour; the PNG frames are
the primary evidence.

Common settings: yaw 45°, pitch 35.264°, char_aspect 2, fixed step 1/60 s, one
step per frame. Seeds: lantern-lane 1203, hill-corner 4401. Stills: grid
240×96, 2640×2036 px. Sequences: grid 240×96, font 8 px, 1200×960 px,
`render_truncated` false. Named house/square/terrace views: 1440×1152 px;
character views: grid 120×60, 720×720 px.

| File | Scene | Camera | Frame / steps | Opened | What it shows |
|---|---|---|---|---|---|
| `out/full-lantern-lane.png` | lantern-lane | scene default | 120 | yes | slate roof with v/A shingles and ridge lines; chimney with orange glow cells; dormers with lit windows; timber wing with lit planks; walker at the door in the warm pool; hedges with red flowers; brick-rhythm path |
| `out/lamp-on.png` | lantern-lane | default | 120 | byte-identical to `full-lantern-lane.png` (`cmp`) | door lamp on |
| `out/full-hill-corner.png` | hill-corner | default | 120 | yes | two separate houses, each with its own roof and chimney, a dark gap and a tree between them (R7 showed one merged roof mass); lit paved square with both figures |
| `out/lamp-off.png`, `out/lamp-blocked.png` | lantern-lane-lamp-off / -blocked | default | 120 | no (generated, not opened) | lamp off / blocked |
| `out/views-lantern-lane/house-f121.png` | lantern-lane | view `house` | 121 | yes | whole house: slate roof, two dormers with lit windows, chimney with two glow cells, lit wall windows, timber wing, lamps |
| `out/views-lantern-lane/character-f90.png` | lantern-lane | view `character` (follow wanderer) | 90 | yes | walker: narrower brim, lit face rows under it, red coat, blue trousers in stride, dark boots, lantern glow; a thin post crosses the body, figure still reads |
| `out/views-lantern-lane/lamp-door-f90.png` | lantern-lane | view `lamp-door` | 90 | yes | door lamp head lit, warm worn patch on the path round its base, lit wall behind; walker in front of the door with lit face and lantern |
| `out/views-lantern-lane/terrace-f121.png` | lantern-lane | view `terrace` | 121 | yes | timber terrace posts and rail, tree crown behind, three lit lamps, walker; arch rings/keystones not distinct at this zoom; upper right ~30% empty dark sky |
| `out/views-lantern-lane/full-f121.png` | lantern-lane | view `full` | 121 | yes | whole house in frame, chimney glow, dormers, terrace, lamps, walker; dark margin round the house; nothing clipped |
| `out/views-hill-corner/houses-f121.png` | hill-corner | view `houses` | 121 | yes | both houses apart with a tree and trunk between them; each its own chimney; warm square and both figures between |
| `out/views-hill-corner/lamplighter-f121.png` | hill-corner | view `lamplighter` (follow) | 121 | yes | blue coat, narrow brim, lit face rows, lantern, pole with lit lamp head, paved lit ground |
| `out/views-hill-corner/square-f121.png` | hill-corner | view `square` | 121 | yes | lit oval square, both figures with lanterns and lit faces, two lamp posts, the two houses separated by a dark gap |
| `out/views-hill-corner/full-f121.png` | hill-corner | view `full` | 121 | yes | both houses, tree between, lit square, figures, lamps; whole scene visible |
| `out/dense-lantern-lane.mp4`, `-sheet.png` | lantern-lane | default, then script | 720 frames (12 s), every frame; `wait 240`, 60× `pan 1,0; wait 1`, 30× `pan 0,1; wait 1`, 90× `zoom 1.005; wait 1`, 90× `zoom 0.995; wait 1`, `wait 30`, `reset` | decoded frames viewed (tiles); sheet and mp4 not opened | see `out/frame-diffs.tsv` and the table below |
| `out/consecutive-walk-100-105.png` | lantern-lane | static | 100–105 | yes | scene still; only the walker changes (frames 101/102/105: 158/197/162 cells; 103/104: 23/27) |
| `out/consecutive-panx-270-275.png` | lantern-lane | pan x | 270–275 | yes | one cell per frame; roof, hedge, lamp and path patterns keep their layout |
| `out/consecutive-pany-310-315.png` | lantern-lane | pan y | 310–315 | yes | one row per frame; thin lamp posts keep one shading, no light/dark flip seen |
| `out/consecutive-zoomin-400-405.png`, `consecutive-zoomout-460-465.png` | lantern-lane | zoom in / out | as named | yes | even scale steps; patterns kept; walker readable (clearest in zoom out); large dark empty lower-right ground at these zooms |
| `out/dense-character-close.mp4`, `-sheet.png` | lantern-lane | target 6.9,6.4,1.3 zoom 30 (`lamp-door`) | 180 frames (3 s), every frame | decoded frames viewed (tile); sheet and mp4 not opened | gait through the lamp pool |
| `out/consecutive-close-60-65.png` | lantern-lane | as above | 60–65 | yes | background identical by eye; walker alternates stride poses; body, shadow and warm light move together |
| `out/frame-diffs.tsv` | both sequences | — | every frame | read | glyph cells changed vs the previous frame |
| `bindings-16fd8c9/` | hill-corner, lantern-lane, -lamp-off, -lamp-blocked, spatial-test, v2-uses fixture lantern | parity scenario | 60 steps per stage | read | `run.txt` (04:29:49 UTC): C++ `build.sh` exit 0, 14460 checks, 0 failures; every scene "all N files identical in Rust, C++ and Python" (21 each, spatial-test 15); Python 33 tests OK. hill-corner controlled `ids [36]` |

## Continuous sequence: changed glyph cells per frame (240×96 = 23040 cells)

From `out/frame-diffs.tsv`, recomputed with `.local/integ/r9-stats.py`.
"After undoing the shift" compares each pan frame with the previous frame
moved by one cell (best of the four directions and no shift). R7 = demo-vq-4
(19ad5f6), same script and camera.

| Phase | Frames | Changed vs previous (min / median / max) | R7 | After undoing the shift | R7 |
|---|---|---|---|---|---|
| static (walker) | 2–240 | 0 / 32 / 245 | 6 / 36 / 273 | — | — |
| pan x | 241–300 | 3703 / 4106 / 4328 | 3886 / 4327 / 4553 | 4 / 35 / 254 | 7 / 36 / 237 |
| pan y | 301–330 | 6586 / 6737 / 6855 | 6718 / 6909 / 7017 | 13 / 36 / 227 | 17 / 36 / 221 |
| zoom in | 331–420 | 1405 / 1600.5 / 2035 | 1465 / 1695 / 2124 | — | — |
| zoom out | 421–510 | 1435 / 1571 / 1779 | 1544 / 1671 / 1866 | — | — |
| hold | 511–540 | 2 / 26 / 248 | 16 / 31 / 213 | — | — |
| reset | 541 | 18010 | 18007 | — | — |

Walker hold (R8-1): in ticks 101–130 the walker's snap moves come as 9 jumps
of 158–197 cells every 3–5 frames; between jumps 0–40 cells change (other
animation), and frame 129 has 0 changed cells. Body, shadow and body light
move in the same frame (tile `consecutive-walk-100-105.png`,
`consecutive-close-60-65.png`).

## set_input alone on hill-corner
`omni-cli render assets/scenes/hill-corner.json --steps 60` with and without
`--move 1,0,0` differ in **332** glyph cells (R7: 518; same method). The
Python `moved.txt` from parity3 is byte-identical to the `--move` render.
`start -> moved` in `effects-hill-corner.txt` is 1271; it also counts the
waypoint walker. Controlled ids `[36]`, as in R7.

Not committed (bulky, reproducible): full parity dirs `.local/integ/r9-bindings-full/`,
raw sequence frames `.local/integ/seq-r9/`, per-view JSON `.local/integ/r9-views-json/`,
move renders `.local/integ/r9-move/`.

Comparison with demo-vq-4: `r7-evidence/out/full-hill-corner.png` shows the
hill-corner roofs as one continuous mass; here they are two houses with a gap.
Residue after pans is equal or lower, and no pan-y flip of thin posts was seen.
Remaining visible gaps: large dark empty areas at the zoomed views and in the
upper part of the full views; arch rings not distinct at the terrace zoom; a
thin post crossing the walker in the close views (correction, R10-2: it is
the walker's own staff, object 45, drawn down the body's centre line, not a
lamp post). F2 (reference comparison)
stays with the supervisor; mp4 playback is left to the supervisor; performance
NOT MEASURED.
