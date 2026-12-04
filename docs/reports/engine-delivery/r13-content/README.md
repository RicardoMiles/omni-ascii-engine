# R13 content9: roof proportion, brightness, figure fill light, Case B tyres

Branch `wt/vq-content9` from main `4fe3604`. Only `assets/**` changed, plus
this folder. The v1 scenes and goldens are untouched. `before/` was rendered
from `git archive 4fe3604 assets` and `after/` from this branch, both with
the same release build (own `CARGO_TARGET_DIR`) on the macOS dev machine.
These are single frames. Performance NOT MEASURED.

## Method

The formulas are the review's own (`.local/review/r13_stats.py`, `r13_sep.py`
and `r13_roof.py`), run at tick 120 on a 240x96 grid. The frames come from
`omni-cli render <scene> --steps 120 --format json`.

- **Roof/other:** blue-dominant fg cells ÷ the other cells of the house and its `-roof` twin.
- **Ring:** cells within 3 of the figure.
- My run reproduced the review's before numbers exactly.

Full PNGs:

```sh
omni-desktop assets/scenes/<scene>.json --dump-png <out>.png --after-frames 120
```

The Case B close views use `assets/scenes/views/render.py` with
`rover-front`, `rover-oblique` and `pod-side` from
`case-b-static.views.json`, at step 1 and zoom 22.

## Numbers

| Measure | Before | After |
|---|---|---|
| lantern-lane roof/other | 1.26 | **0.73** |
| hill-corner house-a roof/other | 0.89 | 0.57 |
| hill-corner house-b roof/other | 1.48 | **0.74** |
| lantern-lane median fg luma | 66.4 | **79.0** |
| hill-corner median fg luma | 58.0 | **78.6** |
| hill-corner ground-only rows | 12 | **4** (rows 0–2, 95) |
| lantern-lane wanderer, figure / ring luma | 103 / 134 | **169 / 161** |
| hill-corner wanderer, figure / ring luma | 110 / 125 | **217 / 184** |
| hill-corner lamplighter, figure / ring luma | 104 / 162 | **223 / 204** |
| lamplighter edge contrast, median \|dL\| (share < 20) | 31 (33 %) | 60 (14 %) |
| lights: lantern-lane (+ lamp-off/-blocked) / hill-corner | 8 / 7 | 12 / 12 |
| Case B grey tyre-glyph luma: rover-oblique / pod-side | 39 / 51 | 93 / 116 |
| case-b-static median fg luma | 63.1 | 82.8 (shared grass surface is lighter) |

With the roof slopes printed as `R` (a colour-free count), the true roof/wall ratio is 0.52 for lantern-lane and 0.67 for house-b. The blue-hue metric was mostly high because cold-lit walls turned blue-dominant.

## Changes

- **Houses** (`models.py`, `scenes.py`):
  - Walls 3.2 → 3.6, depth 4.4 → 3.8 (`HOUSE_HY` 1.9), ridge 1.75 → 1.55. The pitch stays about 39°, so the roof is still steep.
  - The dormers follow the new slope.
  - The houses moved so their fronts keep their place: lantern-lane `house` y 10 → 9.7, hill-corner `house-a` y 11.15 → 10.85.
- **Wall colour:** `timber-wall` lit `#d09458` and `stone-plinth` lit `#a88a68`. These are warmer, so walls stay warm under the cold ambient.
- **Brightness:**
  - ambient `#4e66b4` 0.28 → `#56689e` 0.42;
  - moon 1.05 → 1.25;
  - `grass-ground` lit `#36563a` → `#4a7450`.
- **Hill-corner framing:** zoom 15 → 16, target z 2.0 → 2.1.
- **Figures:**
  - New `fill()` warm rim/fill lights (`#ffc488`, intensity 2.8, radius 3.2, unshadowed, z 1.7) sit on the camera side of the walk paths: 4 in lantern-lane and 5 in hill-corner. That makes 12 lights in each scene.
  - Lighter coat and sleeve lit colours on both rigs, and lighter trousers.
- **Case B tyres:**
  - tyre lit `#4a4a4c` → `#a0a09c`, with emissive 0.2;
  - new `wheel-arch` surface for the arch rings;
  - brighter hub;
  - the wheel track moves out to the body side (`wy = b - 0.02`), so tyres show from the front.

## Frames I opened

- `after/full-lantern-lane.png`: the roof is smaller than the walls, and the wanderer reads bright on the door path.
- `after/full-hill-corner.png`: both figures are bright on the square, the walls are warm, and the empty top and bottom bands are gone.
- `after/case-b/rover-front-f1.png`: tyre edges show at both sides.
- `after/case-b/rover-oblique-f1.png`: wheels show as grey `ooo` rings.
- `after/case-b/pod-side-f1.png`: two clear grey wheels.

## Limits

- 12 lights per scene. The core still uses the 8 strongest lights per hit. The review measured small pops at 12 when lights or the walker move. I checked no motion, so pops from these fills are UNVERIFIED.
- The fills are fixed lights along the loops. A figure off those paths, such as the controlled lamplighter after it moves, gets less fill.
- Case B gets brighter grass too, because it shares `grass-ground`.
