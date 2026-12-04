# R12 content: character form, authored folds/trim, less roof dominance

Branch `wt/vq-content6`, base main `ca23d68`. Only `assets/**` changed.
`before/` was rendered from `git archive ca23d68 assets`; `after/` from this branch.
Single frames from the release build on the macOS dev machine. Large `*.json`
frame dumps were deleted after the numbers below were taken; `.png` and `.txt`
are kept. Performance NOT MEASURED.

## Commands

```sh
cargo build -j 4 --release -p omni-desktop -p omni-cli
python3 assets/models/gen/models.py
python3 assets/scenes/gen/scenes.py
# full + close views only (a copy of each views file with those two views)
python3 assets/scenes/views/render.py <views copy> docs/reports/engine-delivery/r12-content/after/<scene> 121
```

## Views

| Scene | View | Camera | Zoom | Step |
|---|---|---|---|---|
| lantern-lane | full | scene camera, before pitch 35.264, after pitch 30 | 17.5 | 121 |
| lantern-lane | character | follow wanderer, grid 120x60 | before 44, after 36 | 90 |
| hill-corner | full | scene camera, before pitch 35.264, after pitch 30 | 15.7 | 121 |
| hill-corner | lamplighter | follow lamplighter, grid 120x60 | before 44, after 36 | 121 |

The close zoom dropped to 36 so the whole figure (hat to boots) fits the
120x60 grid at the new pitch.

## Numbers (full views)

Roof share is counted on a scratch copy of the assets whose roof surfaces
print only `R`, so it does not depend on colour.

| Scene | Roof cells | House wall cells | Roof / wall | Median fg luma |
|---|---|---|---|---|
| lantern-lane before | 10.6% | 15.0% | 0.71 | 81.8 |
| lantern-lane after | 9.4% | 15.9% | 0.59 | 74.7 |
| hill-corner before | 17.7% | 21.4% | 0.83 | 77.9 |
| hill-corner after | 15.3% | 22.1% | 0.69 | 70.2 |

Top glyphs, before → after:

| Where | Before | After |
|---|---|---|
| Roof (lantern-lane full) | `A` 30%, `v` 23% | `^` 23%, `*` 19%, `~` 16% |
| Wanderer coat (close) | `X` 12%, `x` 7% | `)` 16%, `{` 14% (no `X`) |
| Lamplighter coat (close) | `X` 15%, `x` 10% | `)` 19%, `{` 10% (no `X`) |

Luma is lower because the slate is now a dark grey that recedes behind the
lit walls; the warm windows and pools are unchanged.

## Changes

- Character, both rigs (`walker_rig` in `assets/models/gen/models.py`):
  - The coat skirt flares from a belted waist to a wide hem.
  - A pale hem band and an off-centre front edge sit on the coat.
  - A front slit is carved into the skirt and shows a dark lining.
  - Six rounded fold ridges follow the skirt's slant.
  - Rounded shoulder caps; a smaller chest.
  - Thinner legs, set apart.
  - Rounded ellipsoid boots with boot shafts.
  - Cuffs on the sleeves, and mitten hands with a thumb.
  - The left arm hangs clear of the chest.
  - The hat brim is an ellipsoid with a rounded edge, and the crown has a carved dent.
  - The bedroll and the coat tail are smaller and rounder.
- Materials:
  - Coat and coat-blue: vertical strands with the ramp `.:;!(){`, replacing rows with `X`.
  - New `coat-trim` and `coat-lining`.
  - Roof: graduated slate courses on the front slope, kicked out so each ends in a lip:
    - `roof-eave`: dark, moss-tinted, wide courses.
    - `roof-slate`: ramp ` .,-~^`, with no `A` or `v`.
    - `roof-slate-fine`: narrower courses near the ridge.
  - Barge boards follow the slope of the camera-side gable.
  - Slate is a darker neutral grey; timber walls are warmer, so wall and roof masses part.
- Proportions:
  - Walls 2.9 → 3.2 tall.
  - Ridge 2.1 → 1.75 (about 38°).
  - Eave and gable-end overhang 0.5/0.45 → 0.32/0.3.
  - Taller arched windows and door.
  - Dormers refit to the new slope.
  - Window lights moved up with the sills.
- Camera: pitch 35.264 → 30 in both layouts. This is most of the roof-share drop; proportions alone moved it little.
- The same house asset and constants serve both layouts. Lamp-off and lamp-blocked variants are regenerated from the same generator.

## Limits

- The material schema picks a glyph from the light alone, through the ramp. So a lit roof still shows bands of one glyph per course. More orientation-aware marks need core work (wt/vq-core6).
- Character limbs are still cylinders and ellipsoids. At the default zoom the figure is about 250 cells, so most of the new detail shows only in the close views.
- I checked single frames only, not motion.
