# R11 content: before/after frames

Branch `wt/vq-content5`, base main `fa508ed`. Only `assets/**` changed.
`before/` was rendered from `git archive fa508ed assets`; `after/` from this branch.
Frames are single steps from the release build on the macOS dev machine. Large
`*.json` frame dumps were deleted; `.png` and `.txt` are kept.

## Commands

```sh
cargo build -j 4 --release -p omni-desktop -p omni-cli
python3 assets/models/gen/models.py
python3 assets/scenes/gen/scenes.py
python3 assets/scenes/views/render.py assets/scenes/views/hill-corner.views.json docs/reports/engine-delivery/r11-content/after/hill-corner 121
python3 assets/scenes/views/render.py assets/scenes/views/lantern-lane.views.json docs/reports/engine-delivery/r11-content/after/lantern-lane 121
```

## Views (step 121 unless noted)

| Scene | View | Target / follow | Zoom | Step |
|---|---|---|---|---|
| hill-corner | full | scene camera [7.5, 8.1, 2.0] (before: zoom 13.0) | 15.7 | 121 |
| hill-corner | houses | [7.98, 8.75, 3.13] | 15.5 | 121 |
| hill-corner | square | [7.0, 6.7, 1.2] | 28.0 | 121 |
| hill-corner | lamplighter | follow lamplighter, grid 120x60 | 44.0 | 121 |
| lantern-lane | full | scene camera [6.8, 7.5, 2.45] | 17.5 | 121 |
| lantern-lane | house | [5.5, 9.5, 3.14] | 20.5 | 121 |
| lantern-lane | terrace | [9.9, 6.7, 1.3] | 27.0 | 121 |
| lantern-lane | lamp-door | [6.9, 6.4, 1.3] | 30.0 | 90 |
| lantern-lane | character | follow wanderer, grid 120x60 | 44.0 | 90 |

## Full-view numbers (from the `.json` frames before deletion)

| Scene | Median fg luma | Figure cells | House cells | House cells on frame edge |
|---|---|---|---|---|
| hill-corner before | 62.5 | lamplighter 156, wanderer 149 | 29.0% | house-a 2, house-b 4 |
| hill-corner after | 77.9 | lamplighter 258, wanderer 246 | 39.1% | 0 |
| lantern-lane before | 74.4 | wanderer 244 | 26.9% | 0 |
| lantern-lane after | 81.8 | wanderer 321 | 25.6% | 0 |

The house share in hill-corner rises because the zoom returned from 13.0 to 15.7.

## Changes

- R10-1 hill-corner: house-b turned 45° (gable end to camera) at (12.2, 6.6); house-a at (6.25, 11.15). Collision box follows the turned footprint. Camera target lowered, zoom 15.7.
- R10-2: the staff and right arm moved to the side, outside the torso, on both figures.
- R10-3 lantern-lane: gable 2.5 → 2.1 and larger dormers give the walls more share. New original props (well, barrel, bench) plus pines, bushes and grass fill the top-left sky, upper-right terrace and lower-right ground.
- R10-7: new `lantern-flame` warm emissive surface on both held lanterns.
- Brightness: ambient 0.24 → 0.28, moon 0.95 → 1.05. Character scale 1.1 → 1.2.
- Lamp-off and lamp-blocked variants are regenerated from the same generator.

## Limits

- No warm rim on figures: lantern-lane is at the 8-light cap, and material-level rim needs core changes, which are out of scope.
- Single frames only; motion stability was not checked in this item.
- Performance NOT MEASURED.
