# R12 core6: form shading, figure outlines, orientation marks, light cap

Branch `wt/vq-core6`, base `ca23d68`. Assets and scenes are main's at
`ca23d68`, unchanged. "before" = release build of `ca23d68`; "after" = this
branch. Frames come from content's `assets/scenes/views/render.py` (named
views, desktop `--dump-sequence` glyph PNG plus `omni-cli` text). The JSON
frames were used for the numbers below and are not kept. macOS, Apple
M-series, rustc 1.95.0, `CARGO_BUILD_JOBS=4`, one build or render at a time.
No performance measurement.

```sh
cargo build --release -p omni-cli -p omni-desktop
python3 assets/scenes/views/render.py assets/scenes/views/lantern-lane.views.json docs/reports/engine-delivery/probes/r12/<before|after>/lantern-lane
python3 assets/scenes/views/render.py assets/scenes/views/hill-corner.views.json  docs/reports/engine-delivery/probes/r12/<before|after>/hill-corner
```

## What changed in the core
| Gap (morning review) | Core change |
|---|---|
| Figures are flat colour blocks | **Form term.** Light on a surface scales by `sqrt(N·V / 0.577)`, kept between 0.5 and 1.15. The default oblique face is unchanged; faces turning away darken toward the outline. **Highlight shoulder.** Light up to 1 now fills the ramp below its top 12 %, and only light above 1 (near a lamp) rolls up to the top glyph. Before, every surface lit at ≥ 1 drew the same top glyph (the red coat was an `X` block). **Sky ambient.** Ambient is full on upward faces and 45 % on downward faces, so ambient alone models tops versus undersides. |
| Weak figure/background separation | **Outline from depth breaks.** For edge cells, the cell's own sub-samples and its four neighbours' centre-ray depths are compared (gap 0.35). The ring outside the frame is ray-cast too, so it does not depend on where the frame border falls. The near side gets a lifted rim of its lit colour. The far side, the backdrop just behind an outline, is darkened by up to 60 %. Only colour changes, not the glyph. Only 3D ray depths are read; no frame colour is. |
| Repeated glyph fields (coat `X`, roof `A/v`, stripes) | **Orientation marks.** Between two ramp levels, the glyph is chosen by an anchored threshold. It mixes triangle-wave contour stripes along the surface's slope with smooth value-noise patches. The mark size is the material `feature`, rounded up by octaves to at least 1.5 cells. It is continuous in position, so ray rounding cannot flip it. Texture point and texture normal are in the same frame: asset-local rest pose for `anchor: object` (new `Posed::local_normal`), world for `anchor: world`. Marks are off on thin parts and on rigged figures; their light and pose change every step, so a two-glyph mix boils. |
| 8-light cap | `MAX_LIGHTS` 8 → 32. Each surface point evaluates the `MAX_LIGHTS_PER_HIT` = 8 strongest by unshadowed contribution, ties by light id. The choice depends only on the hit and the lights, so it is stable from frame to frame. No schema change: `lights` is already an array, and old scenes load unchanged. |

v1 goldens (`crates/omni-scene/tests/golden/`) are byte-identical: v1 box
entities take the old face-material path.

## Numbers (from the JSON frames)
| scene | view | cells whose glyph changed | most common glyph share per object, before | after |
|---|---|---|---|---|
| lantern-lane | character | 2271 / 7200 | 54 % | 46 % |
| lantern-lane | full | 10747 / 23040 | 51 % | 47 % |
| lantern-lane | house | 10319 / 23040 | 47 % | 42 % |
| lantern-lane | lamp-door | 10129 / 23040 | 55 % | 47 % |
| lantern-lane | terrace | 10106 / 23040 | 50 % | 42 % |
| hill-corner | full | 12119 / 23040 | 48 % | 44 % |
| hill-corner | houses | 12073 / 23040 | 46 % | 41 % |
| hill-corner | lamplighter | 2563 / 7200 | 43 % | 38 % |
| hill-corner | square | 11079 / 23040 | 42 % | 39 % |

"Most common glyph share" is, per object covering at least 40 cells, the
share of its cells that use its most frequent glyph, averaged over objects.
Lower means less one-glyph fill. In the character view, coat glyphs went
from `X` 247 / `x` 138 to `x` 273 / `=` 251 / `X` 54.

## Stability (R8/R10 checks)
| check | before | after |
|---|---|---|
| unit: `one_row_pan_keeps_thin_post_edges_steady`, `one_row_pan_shifts_world_ground_texture_by_exactly_one_row`, `one_cell_pan_shifts_the_texture_by_exactly_one_cell` | pass | pass |
| lantern-lane, world frozen at tick 300, 30 × `pan 0,1`, glyph/object changes left after undoing the shift (Rust scratch run) | 98 | 99 |
| walker (entity 60) red-coat cells changing glyph per frame, ticks 101–130, median (R6/R8 review method) | 4.6 % | 5.3 % |
| walker glyph changes per frame after the best whole-cell shift (`../../../visual-quality-prototype/probes/r5/walker_churn.py`) | 6.7 % | 7.4 % |

The coat is about 0.7 points busier. Before, it was one saturated `X` block,
which never changed; now it shades across its curve, so a step that moves
the light by a cell flips some boundary cells. With marks on the figure it
was 8.0 % / 9.8 %, so marks are off for rigged figures. The 98 pan-y residue
on `ca23d68` was already there before this change (main's new assets since
R9 measured 0). It is not from this item and was not investigated here.

## Frames I opened
- `after/lantern-lane/character-f90.png` next to `before/…`:
  - the coat now runs `xX` at its lit front to `x+=` toward the sides and hem;
  - dark halo cells separate the legs, coat and staff from the path;
  - the hat crown and brim show two tones.
- `after/hill-corner/lamplighter-f121.png` next to `before/…`:
  - a dark outline runs round the whole figure against the lit square;
  - the blue coat mixes `X x +` with a lighter lit front.
- `after/lantern-lane/house-f121.png` (crop) next to `before/…`:
  - roof slopes mix `v ^ A` along the pitch instead of solid `A` rows;
  - roof edges and the dormer have dark outlines;
  - the whole scene is slightly darker, because light ≤ 1 now tops out at
    88 % of the ramp.

## Tests added
- `crates/omni-core/tests/visual_marks.rs`:
  - `object_marks_turn_with_the_object`: an asset at yaw 0/90°/1.1 rad/180° with the camera turned to match shows the same marks. It fails without the local normal (209 of 901 cells differ).
  - `marks_mix_two_glyphs_on_an_evenly_lit_face_and_follow_its_slope`
  - `a_figure_outline_is_lighter_and_its_backdrop_darker`
  - `more_than_eight_lights_and_each_reaches_its_own_corner`: 20 lights, and the strongest-8-per-hit cut.
- `visual_lighting::ambient_light_is_brighter_on_upward_faces_than_on_walls_and_undersides`
- Adjusted for the new tone curve: `visual_tone::dim_ambient_is_readable_and_full_light_reaches_the_top_glyph` (top glyph now needs light 3, full light is one level under) and `visual_lighting::shade_uses_the_ramp_and_brighter_light_means_denser_glyphs`. Light-sum tests subtract sky ambient. `scene_v2` light-limit test uses `MAX_LIGHTS + 1`.

## For content (wt/vq-content6)
- Scenes may now hold up to 32 lights, for example warm rim and fill lights near figures. Only the 8 strongest at each point count.
- Light ≤ 1 now lands 12 % lower on each ramp, and the top glyph needs light above 1. Scenes tuned on the old curve look a little darker; raise lamp or ambient intensity to taste.
- Object-anchored marks follow `feature` (mark size, at least 1.5 cells on screen). A larger `feature` gives broader marks.
