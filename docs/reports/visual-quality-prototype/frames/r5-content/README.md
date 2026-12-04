# R5 content — composition, character, glyph families, close-ups, controlled v2 entity

Content worker (wt/vq-content2), base main eb29cea (core3: coverage
samples, texture band-limit). Only `assets/**` and the content tests
changed; no core files. Platform: macOS (this machine), release builds.
Performance NOT MEASURED. All images are unedited engine output from
`assets/scenes/views/render.py` (omni-desktop `--dump-sequence` PNG + text,
omni-cli for follow targets). "Frame N" = state after N fixed steps.

## Before / after
| | Before (main eb29cea assets) | After (this branch) |
|---|---|---|
| lantern-lane default | `before/lantern-lane/full-f120.png` | `after/lantern-lane/full-f120.png` |
| house close-up | `before/lantern-lane/close-house-f120.png` (r3 camera 8,12.2,2.0 z42) | `after/lantern-lane/house-f120.png` (view `house`) |
| lamp-door close-up | `before/lantern-lane/close-lamp-door-f120.png` (r3 camera 9.6,6.4,1.6 z48) | `after/lantern-lane/lamp-door-f90.png` (view `lamp-door`) |
| character close-up | `before/lantern-lane/close-character-f1.png` (r3 camera z60) | `after/lantern-lane/character-f90.png` (view `character`, follows the walker, z44, 120×60) |
| terrace | — | `after/lantern-lane/terrace-f120.png` |
| hill-corner default | `before/hill-corner/full-f120.png` | `after/hill-corner/full-f120.png` |
| hill-corner close-ups | — | `houses-f120.png`, `square-f121.png`, `lamplighter-f121.png` |

Sequences (text frames + `sequence.json`):
- `lantern-lane-10s-every10/`: default camera, 600 steps, every 10th frame.
- `lantern-lane-walker-closeup-10s/`: every frame for 10 s, `--follow wanderer --zoom 40 --grid 72x40`.
- `hill-corner-controlled-west-5s/`: `--move -1,0,0 --follow lamplighter --zoom 30 --grid 96x48`, 300 steps every 2nd: the controlled character walks west under `set_input`, legs swing and it faces -X.

Commands: `python3 assets/scenes/views/render.py assets/scenes/views/<scene>.views.json OUT 120`
and `omni-cli sequence <scene> --out-dir DIR --frames N --every K [--move X,Y,Z] [--follow ID --zoom Z --grid WxH]`.
Grid 240×96 (`char_aspect` 2, 1440×1152 px at 6×12 px cells); seeds 1203 / 4401.

## What changed (review r4 F2 gaps, F7-4, F6-1)
1. Composition: lantern-lane is rebuilt compact. The default camera (target
   6.8,7.5,2.45, zoom 17.5) shows the main house uncropped with chimney,
   ridge, planters and door; terrace and crates beside it, trees behind,
   bushes/grass/lamps and a lane rail in front. A far cold `moon` light
   (no shadows) lifts roof slopes and walls by facing, so the blue-grey
   shingled roof separates from the dark green ground. A third lamp lights
   the lane's west end.
2. Character: rig ×1.1 (~2.65 units), legs below a shorter coat, darker
   sleeves and hands, a 0.45 wide brim tilted up so the face shows, staff
   with a lantern on an outer hook (held item, warm), legs 36°, arms 34°,
   staff arm 14°, tails 12°; lower cloth variation. The door lamp's pool
   is on the walker's route, so it passes through warm light.
3. Glyph families: no surface uses `@`. Windows `H`/`M`, lamp glass `O`/`0`,
   roof `^ v A` on staggered bricks, foliage `&`/`8`, flowers `*`, coat `X`,
   sleeves `)`, legs `| l`, boots `U`, skin `e`, hat `=`, band `~`. Pattern
   sizes were raised for core3's band-limit so roof courses and path stones
   keep their structure at the scene zooms.
4. Close-ups: `assets/scenes/views/*.views.json` name the cameras above;
   `assets/scenes/gen/fit.py` computes them from entity bounds.
5. Controlled v2 entity: hill-corner gains the `lamplighter` (same rig,
   blue coat) with `motion: controlled`; test
   `controlled_character_moves_on_a_v2_scene` checks `set_input` moves it
   0.7 units in 30 steps, the walk pose changes and it faces -X.
6. Hill-corner black wedge: the pines that stood back-lit between the
   camera and the square lamp are moved behind the houses; a gate lamp
   lights the front.

## Viewed, and what I saw
I opened every PNG listed above (and walker crops of frames 60/221).
- lantern-lane default: whole house in frame; warm windows, door, lamp
  pools; roof shingles read as tile patches. The lower-left corner is still
  dark ground.
- Character at the default view (frame 60 crop): brim band, scarf and face,
  red coat with darker sleeves and hands, two blue legs with boots, the
  staff and its lantern. Close-up frame 90: the same, larger.
- lamp-door view: lamp, lit door wall and path pool, walker in the pool.
- hill-corner: no black wedge; both characters read in the square's pool.
  The two roofs fill the top half and the bottom fifth is dark ground.

## Limits
- The brim still covers much of the face from 35° above; the face reads as
  a few `o`/`e` cells.
- No real OS keyboard check of IJKL on the lamplighter here; the controlled
  movement evidence is `omni-cli --move` and the test.
- render.py writes a temporary `.view-<name>.json` next to the scene while
  it runs (removed afterwards) so relative `uses` resolve.
