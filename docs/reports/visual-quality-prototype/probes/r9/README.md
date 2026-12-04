# R9 core: walker shadow and light follow the snapped body; steady thin-bar edges

Branch `wt/vq-core5`, base `510b49e`, core commit `352feb7`. Scenes and
assets are main's, unchanged. "before" = release binaries built from
`510b49e`; "after" = this branch. macOS, Apple M-series, rustc 1.95.0.
`CARGO_BUILD_JOBS` ≤ 4, one render at a time. No performance measurement.

## R8-1: body, shadow and light together
- Unit test `visual_figure::a_snapped_figure_keeps_its_shadow_and_light_with_it`:
  - A rigged figure walks 0.1 cell per frame beside a low lamp.
  - On every frame where the drawn body holds still, the whole frame must
    hold still: glyph, colours and object (shadow and coat light included).
  - Before: 6 cells changed on the first held frame (the shadow drifted).
  - After: 0 changed cells on every held frame, with the shadow present
    (floor fg.r spread > 40).
- lantern-lane, walker (entity 43), ticks 101–130 (Rust scratch run, not
  committed, same red-coat method as the R6/R8 reviews):
  - coat cells changing glyph per frame, median: before 6.6 %, after 5.3 %
    (raw, including step frames)
  - held frames only: median about 4 % before, 3 % after
- `../r5/walker_churn.py <omni-cli> assets/scenes/lantern-lane.json 43 101 130`:

  | | before | after |
  |---|---|---|
  | walker raw changes / frame | 44.6 / 259 (17.2 %) | 43.1 / 259 (16.7 %) |
  | after the best whole-cell shift | 18.6 (7.2 %) | 17.8 (6.9 %) |

  The rest is limb swing (pose changes every frame) and step frames.
- Frames: `before/walker-f102-105.png` and `after/walker-f102-105.png`.
  - Each is four desktop frames side by side: `--dump-png --after-frames
    102..105`, default camera, crop 530×840 px at (1240, 1058). This is
    cells 112–164, rows 50–91.
  - I opened both. Body and coat glyphs look alike in both.
  - The shadow change is in colour on dark ground cells. It is small at
    this zoom; the unit test is the firm evidence.

## R8-7: thin post edge on vertical pan
- Unit test `visual_lighting::one_row_pan_keeps_thin_post_edges_steady`:
  - It uses the lantern-lane west lamp: same parts, iron material, light,
    moon, ambient, camera (target 6.8, 7.5, 2.45, zoom 17.5) and 240×96 grid.
  - It runs 30 pans of dy = 1, plus two zooms off the post axis.
  - Before: 2 glyphs flipped (cell 100,74 on cage bar 2, `!` ↔ `|`, the
    review's cell). After: 0.
- lantern-lane, world frozen at tick 300, 30 × `pan 0,1`, glyph/object
  changes after undoing the one-row shift (Rust scratch run):
  - before: 3 (all at cell 100,74 → bar 2 of lamp-west)
  - after: 0
- Cause: the exact normal on a 0.02-radius bar turned with 1e-6 ray
  rounding next to its light. Cells won by a thin part now shade with a
  view-facing normal.

## Known limit
A part edge that lies exactly on a sample column is still decided by
float rounding. One case is a pole centred on the camera target at zoom
20, whose edges fall on the cell-boundary samples. Any point sampler has
this; the test avoids that exact alignment and says so.
