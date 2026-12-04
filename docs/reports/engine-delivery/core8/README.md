# core8 — thin-part stability, pop guard (R14-1, R14-6, R14-7, R14-8)

Branch `wt/vq-core8` from b17badb. Performance: NOT MEASURED. Numbers come
from a scratch probe (not committed) that replays
`.local/review/r14-cb/targets.txt` on `assets/scenes/case-b-drive.json`
(480x192, zoom 15) and counts cells that show glyph A, B, A in three
consecutive steps with the same car object in all three (rover + pod).

## R14-1 results (steps 361..450, the left turn and after)

| | mean A-B-A cells/step | max |
|---|---|---|
| before (b17badb) | 29.9 | 43 |
| after | 16.4 | 27 |

Steps 361..400: 33.2 / 43 before, 20.0 / 27 after. Left: pillar_c, tail,
hood (flat painted parts crossing the 4-glyph ramp as light changes);
not fixed, scene data (`vehicles.json` thickening, other chat) helps there.

Causes found (probe flags): object-anchored mark stripes on curved parts were
measured from the asset origin, so stripe frequency grew with distance from
it (rover tail lamps, wheels, nose); thin bars won cells by sample votes and
flipped between neighbouring cells; belts/trims thinner than a cell had a
large projected box so were not treated as thin.

Changes (omni-core only):
- `shading.rs`/`surface.rs`: stripe phase of curved parts (ellipsoid,
  cylinder, cone) is measured from the part centre (`curved_centre`).
- `render.rs` `thin_owner`: a thin part is drawn in the cell where the
  midpoint of its hit interval along a vertical/horizontal probe falls, so
  each column/row shows it in exactly one cell; deterministic, no state.
- `BAND_CELLS`: parts thinner than a cell on screen (belt, trim) are thin
  even when their projected box is large (limited by `BAND_MAX_AREA`).
- `face_mix`: a non-thin cell spanning several faces of one part shades from
  the mean light/normal of up to 4 of its samples.
- Coverage pass tests only entities whose projected bounds reach the cell
  (same hits, fewer tests; ray tests 1.73M -> 0.85M on this window).

Test: `crates/omni-core/tests/visual_yaw_stability.rs` (car-like asset,
1 degree/step): mean 2.6 / max 8 before, 1.2 / 5 after; limits 2.0 / 6, so
the old code fails it.

## R14-8
`light_many.rs::many_moving_lights_..._pan` now also counts fg luma jumps
> 6 between steps for 16 close unshadowed lights, 4 moving: max 27 per step
with all lights, up to 69 with `MAX_LIGHTS_PER_HIT = 8` (mutation run);
limit 40, so the old cut fails it.

## R14-6
Kept as is. Irradiance is monotone; final colour can drop by <= 5.5 of 255
(hue is normalised to mean 1). Normalising only above tone 1 would add a
kink. Wording for docs: "adding a light never lowers irradiance", not
"never darkens". Comment added in `shading.rs`.

## R14-7
Not worked on (time). Static-cell A-B-A in the turn window: 267 before,
265 after, unchanged.

## v2 frames changed
Glyph cells differing at step 121 (text frames, before vs after):
lantern-lane 2905/23040, hill-corner 2618/23040, case-b-static 1413/23040.
Cause: curved-part stripe origin (pines/cones, wheels, ellipsoids, poles)
and thin-part ownership. v1 goldens unchanged (`git diff b17badb --
crates/omni-scene/tests/golden` empty). Frames opened:
`frames/lantern-lane/full-f121.png`, `frames/case-b-static/rover-oblique-f121.png`;
look as before, no new gaps seen. Moving-image check of the drive: NOT done.
