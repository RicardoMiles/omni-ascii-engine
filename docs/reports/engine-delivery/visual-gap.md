# Reference and engine visual gap — initial supervisor audit

Observed 2026-12-03 ~21:20–21:22 UTC. Reference: https://www.instagram.com/reel/Df_JH2FhK_G/ (@ztryfu).
Reference actually played in in-app browser after dismissing signup overlay. Screenshots of changing close-up poses and wider architecture were viewed in supervisor chat. No exact video timecodes exposed. This is qualitative observation, not a claim to inspect source/render technology or measure speed.
Current image actually opened: `.local/visual-review/courtyard-default.png` (old prototype evidence; main still 52da712, no round-2 accepted render). Do not relabel it as latest improved output. Actual updated full/close/continuous evidence is still pending.

| Dimension | Reference observed | Baseline observed / verification limit | Required engineering response |
|---|---|---|---|
| Silhouette and detail | Steep roof profile, repeated arched warm openings, thin railing/posts, vegetation; small details readable at scene scale | Courtyard surfaces and vegetation are broad, regular character patches; little articulated shape/detail | Non-box primitives/composites, separate visual bounds, reusable trim/arch/rail/plant assets; whole-scene and close-up views |
| Character and animation | Broad hat rim, clothing contour/folds, limbs and held-object silhouette; visibly different poses between viewed frames | Baseline uses P/Y and similar letter columns; no readable articulated anatomy or verified gait | Original character rig with clear head/body/limbs/accessory hierarchy, gait tied to simulation/distance; >=10s actual continuous evidence |
| Surface glyph material | Spatially varied dense marks convey fabric/ground/building texture; glyph direction/density contributes to form | Large areas repeat identical =, H, *, %, & glyphs by face | Surface-position/normal based deterministic selection, distinct materials, stable world/object texture anchoring; avoid screen-space random noise |
| Light and occlusion | Warm openings stand out against cold dark building/environment; character close-up has bright form separation | Colored lamps/objects exist but screenshot does not establish surrounding light contribution or shadow correctness | Warm local surface illumination, attenuation/normal response/occlusion; paired lamp on/off and occluder shots; no claim about reference light algorithm |
| Composition/readability | Wider view has layered building/terrace/rail/vegetation, then close-up communicates character detail | Baseline has much empty black area and small low-detail focus; report view vs live window cropping separately | Camera framing and art hierarchy at equal visible world scope, fit complete viewport, preserve informative contrast |
| Continuous stability | Reference playback produced changed character poses and broader camera framing; complete motion artifact review still needed | A static baseline screenshot cannot prove stability; current round continuous sequence pending | Observe actual sequence for shimmer, texture swimming, popping, animation continuity; no frame-rate sampling |

## Verdict and next evidence
Baseline is substantially below the observed reference in asset/character/material detail and visual hierarchy. F2 is NOT PASSED. Reference access is now available, superseding initial web-tool access failure; this does not imply that the new engine quality has been verified.

Capture from an identified integrated build: full scene, asset/material close-up, character close-up, light on/off + occlusion, second layout, at least 10 seconds of continuous movement/camera sequence. Record commit, scene, camera, seed, steps, grid and window dimensions. View actual outputs and update each row with links and result; fix material gaps before total acceptance. Real OS keyboard/mouse validation stays separate from scripted motion. No AI-generated or retouched substitute images, no benchmark/profiling/FPS/RSS measurement.

## R3 integrator observations — build 65a8108 (demo-vq-2), viewed 2026-12-03 22:31–22:36 UTC
Observer: integrator chat-17 (not the supervisor). Current engine output only, not a reference comparison; the reference was not re-viewed by the integrator. Files: `r3-evidence/README.md` (which ones were opened).

| Dimension | Current build observed | Remaining gap (integrator view) |
|---|---|---|
| Silhouette and detail | Steep gable roofs with roof courses, carved arched windows/doors glowing warm, terrace with rails, crates, round trees, conifers, lamp posts; two layouts | Thin rails and small props are only a few cells at the default zoom; no balconies/overhanging trims beyond the asset set |
| Character and animation | Wide-brim hat, red coat with darker folds, pack and staff readable in close-up; leg/arm poses change between frames of the 3 s close sequence | At default zoom the walker is ~6×12 cells; face/hands not readable; gait has one swing joint per limb (no knees) |
| Surface glyph material | Roof rows, wall bricks/planks, sparse ground blades; texture fixed to surfaces (one-cell pan test exact) | Large wall areas still read as repeated `%#@` runs in places; fewer glyph families than the reference |
| Light and occlusion | Cold dark ground with warm lamp pools; lamp off removes the pool; blocker cuts it; windows emissive | Spill falloff is soft and wide; no visible warm rim on the character from lamps at default zoom |
| Composition | Default view frames house, lamps and walker loop; hill-corner frames two houses and the lamp pool | Upper-left sky/roof band is a large dark area; walker sometimes near the frame edge in hill-corner |
| Continuous stability | Contact sheets of 720- and 180-frame sequences show no glyph re-roll between tiles; render never truncated | mp4 playback not reviewed by the integrator; supervisor review needed |

F2 remains NOT PASSED / UNVERIFIED until the supervisor compares this build with the reference.

## R5 integrator observations — build e1c13b9 (demo-vq-3), viewed 2026-12-04 00:50–01:07 UTC
Observer: integrator chat-17 (not the supervisor). Current engine output only, not a reference comparison. Files: `r5-evidence/README.md` (which ones were opened).

| Dimension | Current build observed | Remaining gap (integrator view) |
|---|---|---|
| Silhouette and detail | Lantern-lane default view shows the whole house (demo-vq-2 cut it): roof with a blue moon rim, warm windows, terrace with rail, planters, lamp pool on the path; hill-corner pines moved off the houses | Roof plane is a large uniform `v^A` field; small props still only a few cells at default zoom |
| Character and animation | Walker close-up: hat, red coat, staff, blue legs, warm lantern at the hip; lamplighter: blue coat, raised lantern, staff; walk tiles change pose frame to frame | Face and hands not readable; at default zoom both characters are small |
| Surface glyph material | No `@` in any material; walls, roof, ground and foliage use distinct glyph families | Ground and path still read as long `+=-` runs |
| Light and occlusion | Warm lamp pool and lit door wall in the lamp-door view; lamp off removes the pool | Most of the frame stays very dark at the default camera |
| Composition | Uncropped house, terrace and lamp in one default view; named views frame house, terrace, lamp-door and characters | Large dark margins around the diamond-shaped ground |
| Continuous stability | Pan tiles shift one cell per frame with static surfaces keeping their glyphs; zoom tiles step evenly | mp4 playback not reviewed by the integrator; supervisor review needed |

F2 was UNVERIFIED when written; the supervisor's 2026-12-04 comparison made it FAIL for demo-vq-6 (see the top section).

## F2 = FAIL for demo-vq-8 (ee41f6f): R14 review, 2026-12-04
Source: `.local/review/r14-acceptance-review.md` (reviewer chat-30, engine side; the
reference was not viewed, no reference comparison of demo-vq-8 yet). Integrator numbers
from `r14-evidence/README.md`.

| Dimension | Case A (lantern-lane, hill-corner) | Case B (case-b-drive) | Slice on it |
|---|---|---|---|
| Brightness | named views brighter than demo-vq-7: median luma hill-corner full 11.6 → 17.9, lantern-lane full 14.1 → 18.4 (content9) | frame very dark: glyph coverage over near-black bg (R14-3) | wt/vq-caseb2 (R14-3) |
| Character / vehicle | coats one `({)` bracket field, heads `eeee` over `ssss`, no hands or face marks, legs two rectangles | rover reads as a car from the side and oblique; rear is a box; pod a blue-grey blob at f00960; cars 1.5–1.7 % of cells (R14-3) | content11 (Case A coats); wt/vq-caseb2 |
| Architecture / composition | lantern-lane roof still the largest single shape; dormers float as `nn MM` blobs; house-b roof a flat dark-blue block with loose fragments | bottom-left third empty road and ground; the leader drives out of the top edge at the end (R14-2) | wt/vq-caseb2 (R14-2) |
| Material | repeated fields: pines `%&8`, walls `####`/`IIII`, windows `MMMM` | uniform dotted ground; vehicle surfaces mostly one brown/orange `#`/`+` field | wt/vq-caseb2 |
| Light | more than 8 lights now add up (core7); 0 rank pops at 12 lights; adding a light never lowers irradiance, but a different-coloured light can lower a cell's final fg by up to ~5 luma (R14-6) | headlamp pools on the road, blocked by crates and a bush (B3 by eye) | wt/vq-core8 (R14-6) |
| Motion stability | 33 / 24 static-cell A-B-A flickers next to the moving walker in 120 ticks (R14-7) | car parts flicker in turns: mean 20, max 34 A-B-A glyph flips per step on ~874 rover cells (R14-1); steady when straight or stopped | wt/vq-caseb2, wt/vq-core8 (R14-1, R14-7) |

## F2 = FAIL for demo-vq-7 (77dbb2c): R13 review, 2026-12-04
Source: `r13-review.md` (engine side; no reference comparison of demo-vq-7 yet).
- Roofs shrank but are not smaller than the walls: blue roof / other house cells
  1.26 (lantern-lane), 1.48 (hill-corner house-b), 0.89 (house-a) (R13-1). The
  content6 numbers in the table below (0.59 / 0.69) count roof surfaces vs wall
  surfaces differently.
- Frames much darker: median fg luma −15.4 (lantern-lane), −19.8 (hill-corner) (R13-3).
- Figures still darker than their 3-cell ring (103 vs 134, 110 vs 125, 104 vs 162); no warm rim (R13-4).
- No shipped scene uses more than 8 lights (lantern-lane 8, hill-corner 7, case-b-static 7), so the 32-light budget is unused (R13-8).
- The scene slice on `wt/vq-content9` targets roofs, brightness, figure rim light and Case B tyres.

## F2 = FAIL for demo-vq-6 (c00234c): supervisor comparison, 2026-12-04 08:00 London
Source: `morning-2026-12-04/README.md` (Codex supervisor reopened the reference
and viewed R11's `full-lantern-lane`, `full-hill-corner` and `character-f90`).
The R12 review (`r12-review.md`, R12-1) confirms the engine-side gaps. F2 is
**FAIL** for demo-vq-6, not "waiting for the supervisor".

| Dimension | Observed gap (supervisor) | Suggested focus (supervisor) | Slice on it |
|---|---|---|---|
| Character silhouette | Hat, coat, lantern, staff and legs readable; torso and limbs read as assembled blocks; the reference has curved volumes and finer outline | Tapered torso/coat hem, rounded brim, shoulder/hand/boot shapes and separation, same schema | content6 (merged fd8cc59): flared coat with hem/front trim, slit, folds, shoulder caps, round boots, cuffs/thumbs, round brim, dented crown |
| Material and form | Large fields of repeated `X`, `A/v` and stripe glyphs flatten coat and roof | Bounded per-cell coverage/orientation, object-space material scale, authored folds/trim | content6: coat `X` rows → strand ramp `.:;!(){`, graded slate courses; core6 (merged 0101a8c/77dbb2c, demo-vq-7): form/tone shading, object-frame marks |
| Architecture/composition | Roofs dominate both layouts; house/figure/ground hierarchy weak; wall/roof masses merge | Reduce roof dominance; separate eaves, arches, openings, rails | content6: pitch 30, lower ridge, roof/wall 0.71 → 0.59 (lane), 0.83 → 0.69 (hill); content8 (merged cd76aa5): house -X wall stone band, courses, posts, shuttered windows, planters; house gap 14 → 26 cols |
| Lighting | Warm windows and pools visible; figures flat colour blocks with weak edge separation | Directional form shading and figure/background separation; the 8-light cap is a constraint, not an exemption | core6 (merged 77dbb2c): 32 lights, form shading; core7 (merged 59bd0fc..8326e9f, demo-vq-8) removed the 8-per-hit cut: every light is evaluated per hit |
| Animation | Walking poses differ; whole-cell stepping documented | Judge gait, foot contact, arm/lantern motion and stepping in playback | none yet; open |

Also open from the R12 review: R12-5, hill-corner house-b's turned side wall is
a large flat `#`/`*` field and the houses touch at the lower walls (content8
adds the stone band, courses, posts, shutters and planters and widens the gap;
not yet viewed by the supervisor). Figures measured 50–75 luma darker than
their 3-cell ring at c00234c (`r12-review.md`).

## R11 integrator observations — build c00234c (demo-vq-6), viewed 2026-12-04 07:40–07:51 UTC
Observer: integrator chat-17 (not the supervisor). Engine output only, not a reference comparison. Files: `r11-evidence/README.md`.

| Dimension | Current build observed | Remaining gap (integrator view) |
|---|---|---|
| Silhouette and detail | Lantern-lane: dormers, chimney glow, gable with arched lit windows; pines and trees now fill the former empty sky; bench and crate props. Hill-corner: house-b turned 45° shows a long lit side wall and a lit dormer; tree between the roofs | Lantern-lane roof still the largest plane; arch rings not distinct at the `terrace` zoom |
| Character | Figures larger (content5: 258/246 cells at hill-corner default); the walker's staff is a bar beside the coat, the red coat is whole (R10-2 addressed); lit face rows; warm held lanterns on the walker and in `square` | Lamplighter's chest block still reads grey in the `lamplighter` view (R10-7 partly addressed); no hands; no warm rim light on figures |
| Material | Shingle roofs, timber planks, path planks, hedges with flowers, tree `A` fill | Terrace still dim brown |
| Light | Door lamp pool, lit walls, warm lantern flames, warm squares; content5 luma 62.5 → 77.9 (hill-corner) and 74.4 → 81.8 (lantern-lane) | Figures get no warm rim from nearby lamps (open F2 gap): lantern-lane uses all 8 lights (`MAX_LIGHTS`, `light.rs:18`) and a material-level rim needs core changes (`r11-content/README.md`) |
| Composition | Dark empty areas much smaller; hill-corner top sky ~5–8 % (R9 ~17 %); no eave at the frame edge (R10-1 addressed) | Hill-corner houses still meet visually at the lower walls behind the square in `houses`; top-left ~15 % dark in `house` |
| Stability | Pan x / pan y residue median 31 / 25.5 (R9: 35 / 36); no flicker seen in the six tiles; walker body and lantern move together | Walker still moves in whole-cell jumps (9 in 30 frames); mp4 not played; supervisor review needed |

### R10 gaps after content5 (still F2)
| ID | State at c00234c |
|---|---|
| R10-1 | addressed: zoom 15.7, house-b turned, figures 258/246 cells, no eave at the frame edge |
| R10-2 | addressed: staff at the side hand on both figures |
| R10-3 | partly: dark areas filled, dormers larger; the roof is still the largest plane |
| R10-7 | partly: lantern flame warm in `character` and `square`; in the `lamplighter` view the chest block still reads grey |
| new | no warm rim on figures: lantern-lane is at the 8-light cap (hill-corner uses 7); a material rim needs core work |

F2 was UNVERIFIED when written; the supervisor's 2026-12-04 comparison made it FAIL for demo-vq-6 (see the top section).

## R9 integrator observations — build 16fd8c9 (demo-vq-5), viewed 2026-12-04 04:45–05:09 UTC
Observer: integrator chat-17 (not the supervisor). Engine output only, not a reference comparison. Files: `r9-evidence/README.md`.

| Dimension | Current build observed | Remaining gap (integrator view) |
|---|---|---|
| Silhouette and detail | Lantern-lane house: two dormers with lit windows, chimney with orange glow cells, shingle roof with ridge lines. Hill-corner: two separate houses with a dark gap and a tree between (R8-3 addressed) | Arch rings and keystones not distinct at the `terrace` zoom |
| Character | Narrower brims; lit face rows under the hat; red or blue coat, legs in stride, boots, held lantern (R8-2 addressed) | No hands; a vertical bar splits the walker in `character` and `lamp-door` (the R10 review shows it is the walker's own staff, object 45, not a lamp post: R10-2); figures small at default zoom |
| Material | Shingle v/A roofs, timber planks, brick-rhythm path, hedges with red flowers | Path still mostly `+=-` |
| Light | Door lamp pool and worn patch on the path; lit wall behind the door lamp; warm square in hill-corner (R8-6 addressed) | Default frame still dark overall |
| Composition | Full views show the whole house or both houses, nothing clipped | Large dark empty areas: top sky in full views, lower right in zoom tiles, upper right in `terrace` |
| Stability | Pan x / pan y residue median 35 / 36; no thin-post flip seen on pan y; walker body, shadow and light move together (R8-1 addressed) | mp4 not played; supervisor review needed |

F2 was UNVERIFIED when written; the supervisor's 2026-12-04 comparison made it FAIL for demo-vq-6 (see the top section).

### Open F2 gaps from the R10 review (at demo-vq-5, `r10-review.md`)
| ID | Gap | Where |
|---|---|---|
| R10-1 | hill-corner houses were split by zooming out (zoom 15.5 → 13.0): figures about 40 % smaller (wanderer 245 → 146 cells, lamplighter 258 → 156), median fg luma 74 → 61, top ~18 % empty sky, both outer eaves touch the frame edge | `assets/scenes/hill-corner.json` camera and house layout |
| R10-2 | the vertical bar through the walker's coat is its own `staff` part (object 45), drawn down the body's centre line; it splits the torso in `character`, `lamp-door` and `close-60-65`. R9 notes called it a lamp post | character asset (`characters.json`) |
| R10-3 | lantern-lane roof still the largest plane (house 26.9 % of cells); small dormers (~6 cells); empty upper-left in `house`, upper-right in `terrace`, lower-right in zoom frames | lantern-lane layout and house asset |
| R10-7 | the lamplighter's held lantern reads grey-white, while post lamp heads and the walker's lantern are warm | lamplighter asset lantern material |

Content5 (`wt/vq-content5`) worked these four; state at c00234c in "R11" above. F2 stays UNVERIFIED.

## R7 integrator observations — build 19ad5f6 (demo-vq-4), viewed 2026-12-04 03:08–03:10 UTC
Observer: integrator chat-17 (not the supervisor). Engine output only, not a reference comparison. Files: `r7-evidence/README.md`.

| Dimension | Current build observed | Remaining gap (integrator view) |
|---|---|---|
| Silhouette and detail | Slate roof rows with eave and a lit dormer; arched window surrounds; chimney; path curbs | Roof is still the largest single plane in the house view |
| Character | Hats have pale rims and fill in `lamplighter`, `square` and `character` (R6-4 addressed) | No face or hands; figures small at default zoom |
| Material | Ground patches and curbs break the path and ground runs | Path still mostly `+=-` |
| Light | Warm pools and lit walls in `square`; ambient 0.24 lifts the default frame | Default frame still dark overall |
| Composition | Ground fills the frame; no black margins | — |
| Stability | Pan y residue median 36 cells (walker), as pan x; zoom tiles step evenly | mp4 not played; supervisor review needed |

F2 was UNVERIFIED when written; the supervisor's 2026-12-04 comparison made it FAIL for demo-vq-6 (see the top section).

### Known motion trait at demo-vq-4 (R8 review R8-1)
The walker is drawn on whole cells (core4 figure snap). At the default camera it
holds still for 2–4 frames, then jumps one column or one row (9 jumps in ticks
101–130). Its shadow and lantern light use the true position and move smoothly,
up to half a cell from the body. This removed the coat churn (red coat 16.3 % →
6.3 % per frame). The supervisor judges in mp4 playback whether it reads as a
stepped gait or as jitter.

At demo-vq-5 (core5) the shadow and body light move with the snapped body in
the same frame; the whole-cell steps remain (9 jumps in ticks 101–130).
