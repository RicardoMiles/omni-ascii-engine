# R13 independent review — demo-vq-7 (77dbb2c), report on main 4fe3604

Reviewer: kirocrew-worker chat-29 (claude-opus-5.5), read-only. I wrote none of this work.
Time: 2026-12-04 10:59–11:55 UTC (`date -u`). Platform: macOS arm64 (same machine as the integrator), cargo/rustc 1.95.0, CPython 3.12 (`python3`) and 3.9.6 (`/usr/bin/python3`).
Checkout: `git worktree add --detach .local/review/wt-r13 77dbb2c` (tag `demo-vq-7` peels to 77dbb2c, tag object 33c4786). Removed at the end.
Target dir: `CARGO_TARGET_DIR=.local/review/r13-target` (new, not shared). Core6 experiments in a `git archive 77dbb2c` export `.local/review/r13-core6/` with its own `r13-core6-target`. `CARGO_BUILD_JOBS=4`. One build at a time; renders ran beside the parity runs but no build ran during either.
No benchmark, profiling, frame-rate or memory sampling. No GUI input; no `.app` opened.
Reference: I did not view either reel. Reference statements come only from `visual-gap.md`, the morning README and `case-b-vehicle-follow.md`.
All outputs are under `.local/review/` with prefix `r13`.

## What I reproduced

| Check | Result | Evidence |
|---|---|---|
| `cargo fmt --all -- --check` | exit 0 | `r13-cargo.log` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 | `r13-cargo.log` |
| `cargo test --workspace --locked` | **255 passed**, 0 failed, 1 ignored, 36 test binaries | `r13-cargo.log` |
| `cargo build --workspace --release --locked` | exit 0 | `r13-cargo.log` |
| `bindings/cpp/build.sh` | exit 0, 14460 checks, 0 failures, C11 smoke OK (also in each of the 10 parity runs) | `r13-bind.log`, `r13-bind/*/` |
| Python unittest 3.12 / 3.9.6 | 35 OK / 35 OK (incl. `test_example.py`, which runs `run_scene.py` as a script) | `r13-bind/py-tests.log`, `r13-bind/py39-tests.log` |
| `parity3.sh <scene> <out> 60`: lantern-lane, -lamp-off, -lamp-blocked, hill-corner, v2-uses fixture lantern, spatial-test, **case-b-static** | 21/21/21/21/21/15/21 files identical in Rust, C++, Python | `r13-bind/<scene>/parity3-result.txt` |
| `parity3.sh --light`: lantern-lane `lamp-door`, -lamp-blocked `lamp-door`, hill-corner `lamp-square` | 21/21/21 identical | `r13-bind/*-light-*/` |
| What "identical" covers | `.cells` = 16 bytes per cell (`OmniCell`: glyph, fg[3], bg[3], reserved, object u32, depth f32; 368640 B = 23040 cells), plus `.size` and `.txt`, for 7 stages | `_native.py:49`, file sizes |
| My sha256 lines vs `r12-evidence/bindings-77dbb2c/parity3-*.txt` | **identical** for all ten runs (46 lines each, spatial-test 34), `library` line excluded | sorted compare |
| Frozen library | each run loads its own `<out>/lib` copy; all ten show one sha256 `5d6ca0ec…3ac5`, not the integrator's `f6222d32…a86c` (different build dir; see R13-9) | `parity3-result.txt` |
| Named views (`render.py`): lantern-lane ×5, case-b-static full | **byte-identical** to `r12-evidence/out/` | `cmp` |
| `full-case-b-static.png` (`--dump-png --after-frames 120`) | byte-identical to `r12-evidence/out/` | `cmp` |
| `git ls-remote origin` 11:49:09Z | `refs/tags/demo-vq-7` 33c4786 → 77dbb2c; `delivery/demo-vq-7` 726acaf; origin `main`/HEAD 52da712. Local main 4fe3604 (remote-status doc) is not on origin | console |

I did not re-render the 720- and 180-frame sequences (stopped for time). No motion claim below rests on my own sequence.

Images I opened myself: `r13-frames/half-full-lantern-lane.png`, `half-full-hill-corner.png`, `half-case-b.png` (scaled from my `--dump-png` stills); `r13-stills/views-lantern-lane/character-f90.png`, `views-hill-corner/lamplighter-f121.png`, `views-case-b-static/rover-oblique-f121.png` (full size). Not opened: lamp-off/-blocked stills, `house`, `terrace`, `lamp-door`, `houses`, `square`, other five Case B close views.

## Frame statistics at tick 120, 240×96 (`r13_stats.py`, `r13_sep.py`, `r13_roof.py`)

| Measure | lantern-lane c00234c → 77dbb2c | hill-corner c00234c → 77dbb2c | case-b-static 77dbb2c |
|---|---|---|---|
| median fg luma | 81.8 → **66.4** | 77.8 → **58.0** | 63.1 |
| ground object share | 39.3 % → 41.7 % | 41.9 % → 49.7 % | 57.4 % |
| `:` + `,` share of glyphs | 29.1 % → 41.5 % | 30.0 % → 49.4 % | 59.0 % |
| runs ≥ 8 equal glyphs, longest | 784, 155 → 738, 89 | 768, 115 → 679, **240** (a whole row of `:`) | 777, 138 |
| rows that are ground only | — | 12 (rows 0–2 and up to 95) | — |
| roof (blue-dominant cells) / other house cells | 1.86 → **1.26** | house-a 1.34 → **0.89**; house-b 1.82 → **1.48** | — |
| figure luma vs 3-cell ring | 107 vs 155 → 103 vs 134 | wanderer 118 vs 169 → 110 vs 125; lamplighter 108 vs 184 → 104 vs 162 | — |
| figure edge contrast, median \|dL\|; share < 20 | 45, 22 % → 40, 16 % | wanderer 54, 28 % → 56, 19 %; lamplighter 59, 10 % → **31, 33 %** | — |

Roof/wall split uses fg hue because the main roof slopes are parts of the `house` entity (`steep-house`: `roof_front`, `roof_back`, `ridge`) and `house-roof` holds courses, barges and dormers; object ids alone cannot split them.

## Visual check against visual-gap.md (my eyes, engine side only)

| Gap row | 77dbb2c, what I saw | Still a gap? |
|---|---|---|
| Figures flat / blocky | Walker (`character-f90`): red `)(` strand coat with flared hem and fold columns, pale `oooo/eeee` brim rows and `ssss` face rows, dark-blue boots `UUUU`. Lamplighter: blue `()` coat, round brim, warm `0000` lantern at the right hand, legs two dark rectangles. | **Yes.** Coat reads as a shaped garment; head has no features, no hands, legs and torso are still rectangles. The coat is one strand glyph family over its whole area. |
| Large repeated glyph fields | Roof `X`/`A/v` fields are gone; slate shows `~ " ^ = -`. Ground is now `:`/`,` over 41–59 % of all cells; hill-corner has a whole 240-cell `:` row; pines are `&%8` fields. | **Yes, moved to the ground.** |
| Roof dominance | Lantern-lane: the blue roof is still the largest single shape, top centre (rows ~11–74, cols ~15–148). Hill-corner: house-a roof now smaller than its walls; house-b's roof is a large flat dark-blue block (upper right, cols ~153–232, rows ~7–45) with a vertical line through it and two floating `+++nn` dormer fragments at its right edge. | **Yes** for lantern-lane and house-b (ratios 1.26, 1.48). |
| Figure / background light separation | Dark outline and darkened backdrop around figures (core6) are visible on the lit square. Figures stay darker than their surroundings; the gap shrank mostly because the surroundings got darker. In `character-f90` a blue vertical post runs from the top edge down past the coat's right side (cell column ~72). | **Yes.** No warm rim on figures; lamplighter edge contrast fell (median 59 → 31). |
| Composition | Both full frames darker (−15 / −20 luma). Hill-corner: lower ~25 % and top band empty dark ground. | **Worse than demo-vq-6 on brightness and hill-corner emptiness.** |

F2 stays **FAIL** at 77dbb2c on what I saw; nothing above shows the reference gaps closed.

## Findings
Severity: **High** = a claim or status is wrong. **Medium** = a real gap the report should state or fix. **Low** = wording or small reproducibility.

### R13-1 — High (integrator/docs) — "roofs now smaller than walls in both layouts" is not true
- `r12-evidence/README.md` "Verdict" and `demo-index.md` say roof dominance is fixed: "roofs now smaller than walls in both layouts"; the F2 R12 row says "smaller roofs".
- Measured at tick 120: blue roof cells / other house cells = **1.26** (lantern-lane), **1.48** (hill-corner house-b), 0.89 (house-a). Roofs did shrink (from 1.86 / 1.82 / 1.34), but they are still larger than the walls in lantern-lane and house-b, and by eye the lantern-lane roof is still the largest shape.
- Fix: say "roofs smaller than at demo-vq-6; still larger than the walls in lantern-lane and house-b", keep the roof-dominance gap open in `visual-gap.md`. Owner of the art fix: scene (house asset proportions, camera).

### R13-2 — Medium (integrator/docs) — F2 status for the latest tag and stale "core6 not merged"
- The status table and F2 heading say FAIL "for demo-vq-6"; the latest tag is demo-vq-7 and no line gives F2 for 77dbb2c.
- `acceptance.md:68-69` and `visual-gap.md` (gap table, rows "Material and form", "Lighting") still say core6 is "not merged"; it is on main as 0101a8c + 77dbb2c.
- Fix: F2 = FAIL for demo-vq-7 as well (no new reference comparison; engine-side gaps above), and drop "not merged".

### R13-3 — Medium (scene + core; docs) — frames got much darker, not "about −7"
- Median fg luma 81.8 → 66.4 (lantern-lane, −15.4) and 77.8 → 58.0 (hill-corner, −19.8). The README's "content6: median luma about −7" is content6 alone; core6's tone curve (light ≤ 1 tops out at 88 % of the ramp, per `probes/r12/README.md`) darkens it again.
- Hill-corner's lower quarter and top band are empty dark ground (12 ground-only rows, a 240-cell `:` row).
- Fix: report the measured drop; raise lamp/ambient (core6 itself suggests it) or tighten the hill-corner framing. Owner: scene (lights, camera); core only if the tone curve is to change.

### R13-4 — Medium (core + scene) — figures still darker than their surroundings; lamplighter edge weaker
- Figure vs ring luma: 103 vs 134, 110 vs 125, 104 vs 162. The darkened backdrop narrows the gap by darkening the ring, not by lighting the figure.
- Lamplighter edge contrast median 59 → 31, edges with \|dL\| < 20: 10 % → 33 %. The outline helps against the lit square in the image, but by colour it is weaker.
- No warm rim from nearby lamps. Scenes still use ≤ 8 lights (lantern-lane 8, hill-corner 7, case-b 7), so the 32-light budget was not used for rim/fill lights.
- Fix: rim or fill lights near figures (scene), or a figure rim term (core).

### R13-5 — Medium (core) — top-8 light cut pops grow with light count
Rerun of the R12 check on the commit (`r13_many.py`, `r13_many_cmp.py`, `r13-many.txt`; A = as shipped, B = `MAX_LIGHTS_PER_HIT = 32`, everything else 77dbb2c). "Pop" = a non-walker glyph change in A that B does not have; "luma jump" = A changes fg luma > 16 while B changes < 4.

| Scene (lantern-lane +) | E1 walker moving, 120 steps: pops max / frames with any; luma jumps | E2 light ramp, 60 steps: pops max / frames |
|---|---|---|
| 12 lights (R12 snapshot: max 3, 15/120; 0) | **7**, 32/120; 0 | **10**, 49/60; 0 |
| 16 lights (4 more near the door) | **40**, 90/120; **11 max, in 46/120 frames** | 15, 58/60; 1 |

- Pops land on the house door wall and the door path: 700 cells over 120 steps, `house` 290, `path-door` 218, `path-lane` 115; columns 80–189, rows 39–90 (`r13_many_where.py`, `r13-many-where.txt`). The walker's own moving lantern reorders the ranking on static surfaces.
- Shipped scenes have ≤ 8 lights, so the cut never binds today and they show no pops. It will once content uses the 32-light budget (R13-4).
- Fix: fade lights near the cut (weight the 8th–10th by their margin) or add the unshadowed remainder, and add a test with > 8 overlapping lights and a moving light. I did not view these frames as images; cell counts only.

### R13-6 — Medium (scene/core; Case B) — B1 partly, B2–B4 and B6 not built, B5 static only
- B1 (my view): at default zoom the six vehicles read as vehicles. Side views (`rover-side`, `pod-side`, right column) read best: long body, wheels `ooo`, glass `|`, headlamps. Oblique (centre) reads as a car with a `/` hood, blue glass, brown roof and rack, yellow `0000` lamps and a red tail lamp. Front views (left column) read as a tall box with a windscreen and two lamps; the tyres are almost invisible (dark `00` on dark ground) in every view, which removes the strongest car cue. 57 % of the frame is ground, `:`/`,` 59 % of glyphs.
- B3: headlamps are fixed scene point lights (`rover-front-lamps` at [2.096, 10.096, 0.35], radius 3.2, intensity 6), one per parked car; not attached to the vehicle, not directional. A lit `####+++` strip lies in front of the cars.
- B2, B4, B6: no motion, follower, turning, crossing or 10 s clip exists (content README says NOT IMPLEMENTED).
- B5: `case-b-static` parity is identical, but `ids []`, so "moved" = "start" and only light 0 is switched. The ABI has no entity pose/yaw setter and no light position setter (`omni.h`: `set_input`, `camera_*`, `light_set`, `light_count` only), so Rust/C++/Python cannot drive B2/B3 today.
- Needed: entity pose/yaw + local-to-world light attachment in the facade/ABI (core/integrator), a directional or cone headlamp through the general light API (core), a follow controller + script scene (scene), lighter tyre/arch material (scene), and the B6 clip.

### R13-7 — Low (core) — mark_threshold fix: confirmed, coverage is static yaw only
- On the commit, texture point and normal share a frame: `shading.rs:166` `Anchor::Object => (hit.local, local_normal.unwrap_or(hit.normal))`; `Posed::local_normal` = `part.rotation * (frame.inv * n)` (`surface.rs:371`), the rest-pose frame `hit.local` uses.
- `visual_marks.rs::object_marks_turn_with_the_object` tests yaw 0 against 90°, 1.1 rad and 180° with the camera turned to match, 98 % of asset cells equal. **Mutation check:** with line 166 reverted to `hit.normal` the test fails, "turn 1.5707964: 209 of 901 asset cells differ", matching the commit message; restored and diffed clean afterwards.
- Not covered: yaw changing at run time through the simulation (no API yet; R13-6), pitch/roll, and rigged figures (marks are off for them by design).

### R13-8 — Low (integrator/docs) — light-cap claim scope
- `acceptance.md` R12 row says "32 lights with the 8 strongest per hit". True in code, but no shipped scene exceeds 8, so neither the higher budget nor the cut is exercised by any evidence frame. Say so next to the claim.

### R13-9 — Low (reproducibility) — frozen-library sha256 is build-dir specific
- My ten runs all load sha256 `5d6ca0ec…3ac5`; the integrator's are `f6222d32…a86c`, from the same commit. Frame outputs are identical, so this does not affect parity. The sha256 identifies one build dir, not the commit; the report should not present it as a commit fingerprint.

### R13-10 — Low (F8 wording) — local main ahead of origin
- 4fe3604 (remote-status doc) is not on origin; `delivery/demo-vq-7` is 726acaf. Harmless; `remote-status.md` should say which commit it was pushed from.

## acceptance.md claims vs evidence

| ID | Report | My verdict | Why |
|---|---|---|---|
| F1 | PASS | PASS | four checks reproduced: 255 passed, 0 failed, 1 ignored |
| F2 | FAIL for demo-vq-6 | **FAIL, also for demo-vq-7** | gaps above; R13-1 (roof claim wrong), R13-2 |
| F3 | UNVERIFIED | UNVERIFIED | engineering OK; real input on the integrated build not tested (I did not test it either) |
| F4 | PASS | PASS | 14460 checks, 0 failures, C11 smoke OK, frozen `@rpath` copy per run |
| F5 | PASS | PASS (3.9.6 and 3.12) | 35 tests OK on both; `test_example.py` runs the real example |
| F6 | PASS | PASS | ten runs, per-cell glyph/fg/bg/object/depth identical; sha256 lines equal to the integrator's |
| F7 | UNVERIFIED | UNVERIFIED | correctness/release PASS; visual FAIL; no 77dbb2c sequence viewed by anyone; real input open |
| F8 | PASS | PASS | `ls-remote` 11:49:09Z: tag → 77dbb2c, delivery branch 726acaf |
| Case B | B1 draft only | B1 partial, B2–B6 not implemented (B5 static parity only) | R13-6 |

Not checked: either reference reel; real keyboard/mouse; the `.app`; mp4 playback and my own 77dbb2c sequences; the unopened views listed above; other OS/CPU; a fresh clone. Performance NOT MEASURED, by user decision.
