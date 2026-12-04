# R11 evidence — build c00234c (tag demo-vq-6)

Rendered 2026-12-04 07:19–07:40 UTC (file times; run started 07:18:21, exit 0)
on commit `c00234cfb772bc277248053c54ea89dfe6324f5c` (content5 45148df merged as
c00234c, on main 3b40ec2) by the integrator (chat-17), with
`PYTHONDONTWRITEBYTECODE=1 python3 docs/reports/engine-delivery/r11-evidence/make_evidence.py docs/reports/engine-delivery/r11-evidence/out`
after `cargo build --workspace --release --locked`. The script is the R9
script with the names changed (`r9-evidence` → `r11-evidence`, `seq-r9` →
`seq-r11`); nothing else differs. It ran once, without errors. Its command log
was moved to `.local/integ/r11-commands.log` (not committed).

All images are the desktop's own glyph pixels of the CharacterFrame
(`omni-desktop --dump-png` / `--dump-sequence`), not retouched. Close-ups are
content's named views (`assets/scenes/views/*.views.json`) rendered with
`assets/scenes/views/render.py`; its per-view scene JSON was moved to
`.local/integ/r11-views-json/` (not committed). Contact sheets are ffmpeg tiles
of 12 evenly spaced frames at half size. `consecutive-*.png` are 2×3 tiles of
six consecutive raw frames (`.local/integ/seq-r11/<seq>/frame_NNNNNN.png`,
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
| `out/full-lantern-lane.png` | lantern-lane | scene default | 120 | yes | slate roof, chimney glow, dormers, gable with lit windows; pines and trees now fill the upper right (R9: empty); timber terrace; new crates, fence and timber pile lower right; walker at the door with its staff beside the coat and a warm lantern. Roof still the largest plane |
| `out/lamp-on.png` | lantern-lane | default | 120 | byte-identical to `full-lantern-lane.png` (`cmp`) | door lamp on |
| `out/full-hill-corner.png` | hill-corner | default | 120 | yes | two houses; house-b turned 45° shows a long lit side wall and a big roof; tree between; larger figures with lit faces and warm lanterns; top ~8 % dark sky (R9 ~17 %); no house cut at the frame edge |
| `out/lamp-off.png`, `out/lamp-blocked.png` | lantern-lane-lamp-off / -blocked | default | 120 | no (generated, not opened) | lamp off / blocked |
| `out/views-lantern-lane/house-f121.png` | lantern-lane | view `house` | 121 | yes | whole house, chimney with two glow cells, dormers, arched lit gable windows; pines left and right; top-left ~15 % still dark; walker with warm lantern at the door |
| `out/views-lantern-lane/character-f90.png` | lantern-lane | view `character` (follow wanderer) | 90 | yes | the staff is a brown bar at the figure's side; the red coat is whole (R9: a bar down the middle, R10-2); lit face rows under the hat; warm lantern at the hand; legs in stride; door lamp post separate at the right |
| `out/views-lantern-lane/lamp-door-f90.png` | lantern-lane | view `lamp-door` | 90 | yes | door lamp lit, lit wall behind, warm path; walker with warm lantern, staff beside the coat; new bench/crate prop lower right |
| `out/views-lantern-lane/terrace-f121.png` | lantern-lane | view `terrace` | 121 | yes | two large tree crowns fill the upper right (R9: ~30 % empty sky); terrace posts and rail, three lamps; terrace still dim brown; arch rings not distinct at this zoom |
| `out/views-lantern-lane/full-f121.png` | lantern-lane | view `full` | 121 | yes | whole house; pines and trees fill the band behind (R9: dark margin all round); new props; nothing clipped |
| `out/views-hill-corner/houses-f121.png` | hill-corner | view `houses` | 121 | yes | two houses with a dark gap and a tree crown between the roofs; turned house-b with a lit window row, lit dormer and chimney top; square with both figures; the houses still meet visually at the lower walls |
| `out/views-hill-corner/lamplighter-f121.png` | hill-corner | view `lamplighter` (follow) | 121 | yes | blue coat, lit face rows, staff at the side with a warm lamp head; the held lantern block at the chest still reads mostly grey (R10-7 partly addressed) |
| `out/views-hill-corner/square-f121.png` | hill-corner | view `square` | 121 | yes | both figures larger, each with a staff at its side and a warm lantern hanging beside it; lit faces; lamp post; warm paving |
| `out/views-hill-corner/full-f121.png` | hill-corner | view `full` | 121 | yes | both houses, tree between, square, figures, lamp, fence; top ~5 % dark; nothing cut |
| `out/dense-lantern-lane.mp4`, `-sheet.png` | lantern-lane | default, then script | 720 frames (12 s), every frame; `wait 240`, 60× `pan 1,0; wait 1`, 30× `pan 0,1; wait 1`, 90× `zoom 1.005; wait 1`, 90× `zoom 0.995; wait 1`, `wait 30`, `reset` | decoded frames viewed (tiles); sheet and mp4 not opened | see `out/frame-diffs.tsv` and the table below |
| `out/consecutive-walk-100-105.png` | lantern-lane | static | 100–105 | yes | scene still; only the walker changes (frames 101/102/105: 172/216/168 cells; 103/104: 37/38) |
| `out/consecutive-panx-270-275.png` | lantern-lane | pan x | 270–275 | yes | one cell per frame; roof, pines, terrace, lamps, bench and walker keep their glyph patterns; no tearing or flicker seen |
| `out/consecutive-pany-310-315.png` | lantern-lane | pan y | 310–315 | yes | one row per frame; patterns kept; no flicker on roof or trees |
| `out/consecutive-zoomin-400-405.png`, `consecutive-zoomout-460-465.png` | lantern-lane | zoom in / out | as named | yes | even scale steps; planks and bush fill coherent; walker large and whole, in front of the door lamp post |
| `out/dense-character-close.mp4`, `-sheet.png` | lantern-lane | target 6.9,6.4,1.3 zoom 30 (`lamp-door`) | 180 frames (3 s), every frame | decoded frames viewed (tile); sheet and mp4 not opened | gait through the lamp pool |
| `out/consecutive-close-60-65.png` | lantern-lane | as above | 60–65 | yes | background identical by eye; walker alternates stride poses; coat whole with the staff at its side; the held lantern is small and dim at this view |
| `out/frame-diffs.tsv` | both sequences | — | every frame | read | glyph cells changed vs the previous frame |
| `bindings-c00234c/` | six default scenes + three `--light` runs | parity scenario | 60 steps per stage | read | `run.txt` (06:56:12–07:17:24 UTC): every run "all N files identical in Rust, C++ and Python" (21 each, spatial-test 15); C++ `build.sh` 14460 checks, 0 failures in each run; `checks.txt` (07:47 UTC): fmt, clippy OK, 249 passed, 0 failed, 1 ignored, release OK, Python 34 OK |
| `bindings-9686cf1/` | same nine runs | parity scenario | 60 steps per stage | read | pre-content5 run at 9686cf1 (06:15–06:35 UTC), all identical |

## `--light` runs (R10-5)
The default lamp stage switches light 0, which is `moon` in both v2 scenes.
`--light <index|id>` (9686cf1) picks the light by index or by id from the
scene's `lights` array, whose order is the ABI light index. The default stays
0, so the six default runs keep their output.

| Scene | `--light` | Index | Result at c00234c |
|---|---|---|---|
| lantern-lane | `lamp-door` | 3 | all 21 files identical |
| lantern-lane-lamp-blocked | `lamp-door` | 3 | all 21 files identical |
| hill-corner | `lamp-square` | 5 | all 21 files identical (hill-corner has no `lamp-door`). Correction (R12-4): index 5 at c00234c (`effects` header `light5`); it was 6 at 9686cf1 |

Cell counts per stage are in `bindings-c00234c/effects-*.txt`.

## Continuous sequence: changed glyph cells per frame (240×96 = 23040 cells)

From `out/frame-diffs.tsv`, recomputed with `.local/integ/r11-stats.py` (the
R9 script with paths renamed). "After undoing the shift" compares each pan
frame with the previous frame moved by one cell (best of the four directions
and no shift). R9 = demo-vq-5 (16fd8c9), same script and camera. Content5
changed the scene, so the raw counts are not like for like; the residue after
undoing the shift is the stability measure.

| Phase | Frames | Changed vs previous (min / median / max) | R9 | After undoing the shift | R9 |
|---|---|---|---|---|---|
| static (walker) | 2–240 | 0 / 34 / 354 | 0 / 32 / 245 | — | — |
| pan x | 241–300 | 4319 / 4718 / 5117 | 3703 / 4106 / 4328 | 1 / 31 / 288 | 4 / 35 / 254 |
| pan y | 301–330 | 7121 / 7590 / 7748 | 6586 / 6737 / 6855 | 3 / 25.5 / 244 | 13 / 36 / 227 |
| zoom in | 331–420 | 1523 / 1714.5 / 2333 | 1405 / 1600.5 / 2035 | — | — |
| zoom out | 421–510 | 1538 / 1712.5 / 1930 | 1435 / 1571 / 1779 | — | — |
| hold | 511–540 | 3 / 25.5 / 284 | 2 / 26 / 248 | — | — |
| reset | 541 | 19194 | 18010 | — | — |

Walker: in ticks 101–130 the walker moves in 9 whole-cell jumps of 168–216
cells; between jumps 21–42 cells change (other animation). No frame has 0
changes (R9 frame 129 had 0). The walker is larger than in R9 (median 320
cells at 240×96), which raises the jump size.

## Walker coat and door lamp on c00234c (F7, R10-4 method)
The R10 review scripts (`.local/review/r10_coat.py`, `r10_thin.py`) were rerun
on this build at 07:54 UTC (`omni-cli render --format json`, 240×96 ticks
100–130; door lamp zoom 30·1.005^k, k = 0..12, 120×60). Content5 renumbered the
walker `wanderer` to entity **60**; the door lamp stays entity **25**.

| Measure | c00234c | 16fd8c9 (R10 review) |
|---|---|---|
| red-coat glyph change per frame, raw | 4.4 % | 6.2 % |
| red-coat glyph change, after the whole-cell shift | 4.3 % | 5.8 % |
| far cells changed (more than 21 cells from the walker) | 0 | 0 |
| door lamp post width above the base | 3–4 cells | 3 cells |
| widest cage row over k = 0..12 | 14 → 15 → 16, one cell at a time | 14 → 15 → 16 |

Outputs: `.local/integ/r11-f7/coat.txt`, `thin.txt` (not committed).

## set_input alone on hill-corner
`omni-cli render assets/scenes/hill-corner.json --steps 60` with and without
`--move 1,0,0` differ in **503** glyph cells (R9: 332; same method; content5
made the figures larger). The Python `moved.txt` from parity3 is
byte-identical to the `--move` render. Controlled ids `[36]`, as in R9.

Not committed (bulky, reproducible): full parity dirs `.local/integ/r11-bindings/`
(including the `*.log` build logs), raw sequence frames `.local/integ/seq-r11/`,
per-view JSON `.local/integ/r11-views-json/`, move renders `.local/integ/r11-move/`,
F7 renders `.local/integ/r11-f7/`, command log `.local/integ/r11-commands.log`.

Comparison with demo-vq-5: the figures are larger, the walker's staff stands
beside the coat instead of through it, the dark empty areas in lantern-lane are
filled with trees and props, both held lanterns are warm in `square`, and the
pan residue medians are lower (31 / 25.5 against 35 / 36). Remaining visible
gaps: the lantern-lane roof is still the largest plane; the lamplighter's
chest lantern block reads grey in its own view; no warm rim light on figures
(lantern-lane uses all 8 lights); the hill-corner houses still meet at the
lower walls in `houses`; the walker still moves in whole cells. F2 (reference
comparison) stays with the supervisor; mp4 playback is left to the supervisor;
performance NOT MEASURED.
