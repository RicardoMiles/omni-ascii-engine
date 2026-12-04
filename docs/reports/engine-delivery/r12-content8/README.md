# R12 content8: house side wall, Case B colour, roof share and ground

Branch `wt/vq-content8`: `d80523f` (content7) with `2b1359d` (content6)
merged at `889a193`. The merge was clean, and the generators reproduce
the committed JSON. Only `assets/**` changed after the merge.

`before/` was rendered from `git archive 889a193 assets` and `after/` from
this branch, both with the same release build on the macOS dev machine.
These are single frames. Large `*.json` dumps were deleted after the
numbers below were taken. Performance NOT MEASURED.

## Commands

```sh
cargo build -j 4 --release -p omni-desktop -p omni-cli
python3 assets/models/gen/models.py && python3 assets/models/gen/vehicles.py
python3 assets/scenes/gen/scenes.py && python3 assets/scenes/gen/case_b.py
# each with a copy of the views file holding the views listed below
python3 assets/scenes/views/render.py <views copy> docs/reports/engine-delivery/r12-content8/after/<scene> <step>
```

## Views

| Scene | View | Camera | Zoom | Step |
|---|---|---|---|---|
| hill-corner | full | before [7.5, 8.1, 2.0], after [7.85, 7.75, 2.0], pitch 30 | before 15.7, after 15.0 | 121 |
| hill-corner | houses | before [7.98, 8.75, 3.13], after [8.33, 8.4, 3.13] | before 15.5, after 14.8 | 121 |
| lantern-lane | full | scene camera (unchanged) | 17.5 | 121 |
| case-b-static | full | [6.0, 6.0, 0.9], pitch 35.264 | 14 | 1 |
| case-b-static | rover-oblique, pod-oblique, pod-side | vehicle centre, z 0.95; grid 120x60 | 22 | 1 |

## Changes

1. **R12-5, house side wall** (`side_wall_detail()` in the `steep-house-roof` twin, so both layouts get it):
   - on the -X wall: a stone base band, a timber string course and four timber posts;
   - two shuttered glowing windows with sill, head board and a planter, either side of the arched side window.
   - hill-corner `house-b` moved from (12.2, 6.6) to (12.9, 6.1), and the camera was refit so both houses stay in frame. The smallest screen gap between the houses grew from 14 to 26 columns.
2. **Case B cars:**
   - The cream paint keeps its colour: warmer `lit`, emissive 0.4 on paint and hood, 0.3 on the roof.
   - The scene light was made less tinted: ambient `#46785e` → `#56705e`, moon `#9ab8ff` → `#b4c0e0`.
   - Rover paint and hood emissive went up to 0.3.
   - Smaller roof panels, set in from the edges, so a glass band and a dark roof rim frame them from above.
   - Lower cabins: rover 0.75 → 0.66, pod 0.92 → 0.8. Bodies are a little taller.
   - The roof rack sits inside the roof edge, with 2 bars instead of 3.
   - A dark rocker band runs along the lower body sides.
3. **Case B ground:**
   - New `gravel` surface (world-anchored, warm, light glyphs low in the ramp) on both tracks.
   - Two cross lanes run through the front and oblique columns, so those headlamps light gravel.
   - Headlamp lights went from intensity 4.5 to 6.0. Moon 1.2 → 1.1.
   - The grass stays dark green.

## Numbers (Case B full view)

| | Before | After |
|---|---|---|
| Ground/track cells with warm fg luma > 100 | 261 | 1609 |
| Pod mean fg RGB (all pod cells, incl. glass and tyres) | 135, 170, 175 | 158, 172, 154 |

## Limits

- The headlamp pools are point lights (round, also lighting each car's own nose). A real beam needs the spot light on the freeze list.
- The cross lanes are laid out to sit under the parked poses. Moving cars will light whatever ground they pass over.
- Motion and turning were not checked.
