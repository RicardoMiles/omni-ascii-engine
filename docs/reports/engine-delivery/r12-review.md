# R12 independent review — engine-delivery acceptance at demo-vq-6 (c00234c)

Reviewer: kirocrew-worker chat-28 (claude-opus-5.5), read-only. I wrote none of this work.
Time: 2026-12-04 08:02–09:05 UTC (`date -u`). Platform: macOS arm64 (same machine as the integrator), cargo/rustc 1.95.0, CPython 3.12.8 (`python3`) and 3.9.6 (`/usr/bin/python3`).
Checkout: `git worktree add --detach .local/review/wt-r12 demo-vq-6` → c00234c (tag object c9dead7). Removed at the end.
Target dir: `CARGO_TARGET_DIR=.local/review/r12-target` (APFS clone of my R10 target; every workspace crate was recompiled from the wt-r12 paths, see `r12-cargo.log`). A scratch symlink `wt-r12/target -> ../r12-target` let `render.py` find my binaries. `CARGO_BUILD_JOBS=4`. All builds and runs were serial; nothing touched the main `target/`.
No benchmark, profiling, frame-rate or memory sampling was run.
Report under review (main ca23d68): `acceptance.md`, `visual-gap.md`, `r11-evidence/README.md`, `r11-content/README.md`. Commits after the tag (6c52a76, ca23d68) change docs and `tasks.md` only (`git diff --stat demo-vq-6 main -- . ':!docs'` = `tasks.md`, 6 lines). `git diff demo-vq-5 demo-vq-6 -- crates/*/src` is empty: R11 changed assets, binding scripts and tests, not the engine.
Extra input folded in (steer from chat-16): the supervisor's morning check `docs/reports/engine-delivery/morning-2026-12-04/README.md` and its logs (untracked at the time I read it).
Reference: I did not view the reel. Reference statements come only from `visual-gap.md` and the morning README.

All my outputs are under `.local/review/` (prefix `r12`).

## What I reproduced

| Check | Result | Evidence |
|---|---|---|
| `cargo fmt --all -- --check` | exit 0 | `r12-cargo.log` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 | `r12-cargo.log` |
| `cargo test --workspace --locked` | **249 passed**, 0 failed, 1 ignored, 35 test binaries | `r12-cargo.log` |
| `cargo build --workspace --release --locked` | exit 0 | `r12-cargo.log` |
| `bindings/cpp/build.sh` | exit 0, "14460 checks, 0 failures", C11 smoke OK | `r12-bind.log`, `r12-bind/cpp-build.log` |
| Python unittest, 3.12.8, my `libomni_ffi.dylib` | 34 run, OK, 0 skipped | `r12-bind/py-tests.log` |
| Python unittest, 3.9.6 | 34 run, OK | `r12-py39-tests.log` |
| Python example `run_scene.py`, 3.9.6 | **exit 1**, `TypeError: write_text() got an unexpected keyword argument 'newline'` at line 97 | `r12-py39.log` |
| `parity3.sh <scene> <out> 60`: lantern-lane, -lamp-off, -lamp-blocked, hill-corner, v2-uses fixture lantern, spatial-test | 21/21/21/21/21/15 identical in Rust, C++, Python | `r12-bind/<scene>/parity3-result.txt` |
| `parity3.sh --light`: lantern-lane `lamp-door`, -lamp-blocked `lamp-door`, hill-corner `lamp-square` | 21/21/21 identical | `r12-bind/*-light-*/` |
| My sha256 lines vs `r11-evidence/bindings-c00234c/parity3-*.txt` | identical for all nine runs (42 lines each, spatial-test 30) | sorted compare |
| Light index chosen by `--light` | lantern-lane `lamp-door` → **3**, hill-corner `lamp-square` → **5** (effects header `light5`) | `r12-bind/*/rust/effects.txt` |
| hill-corner `--move 1,0,0` vs none, 60 steps | **503** cells differ; Python `moved.txt` byte-identical to the `--move` render; `ids [36]` | `r12-hc-still.txt`, `r12-hc-move.txt` |
| Stills (`--dump-png --after-frames 120`): full ×2, lamp-off, lamp-blocked | all four **byte-identical** to `r11-evidence/out/` | `r12-stills/` |
| Named views (`render.py`, 5 + 4) | all nine **byte-identical** | `r12-stills/views-*/` |
| 720-frame lantern-lane sequence, R9/R11 script | **720/720** text frames identical to `.local/integ/seq-r11/dense-lantern-lane` | `r12-seq/`, `r12-seq-diffs.tsv` |
| 180-frame close sequence | **180/180** identical (first attempt cut by my tool timeout at frame 148; rerun whole) | `r12-seq-close/` |
| `git ls-remote origin` 08:56:51Z | `refs/tags/demo-vq-6` c9dead7 → c00234c; `refs/heads/delivery/demo-vq-6` 6c52a76; origin `main`/HEAD 52da712 | console |

Images I opened myself: `r12-frames/half-full-lantern-lane.png`, `half-full-hill-corner.png` (half size); `views-lantern-lane/character-f90.png`, `views-hill-corner/lamplighter-f121.png` (full size); `v-hill-corner-houses-f121.png`, `v-hill-corner-square-f121.png`, `v-lantern-lane-house-f121.png`, `v-lantern-lane-lamp-door-f90.png` (scaled to 1000 wide); six-frame tiles `walk-101-106.png` (crop 300×400 at 520,420), `panx-270-275.png` (crop 400×400 at 400,400), `close-60-65.png` (crop 400×600 at 400,200). Not opened by me: terrace view, both `full-f121` views, lamp-off/-blocked stills, pan-y/zoom tiles, the mp4s.

## Per-frame counts (my build, same as R11 README)
| Phase | Changed glyphs min / med / max | After undoing the shift |
|---|---|---|
| static 2–240 | 0 / 34 / 354 | — |
| pan x 241–300 | 4319 / 4718 / 5117 | 1 / 31 / 288 |
| pan y 301–330 | 7121 / 7590 / 7748 | 3 / 25.5 / 244 |
| zoom in / out | 1523 / 1714.5 / 2333 · 1538 / 1712.5 / 1930 | — |
| hold 511–540 | 3 / 25.5 / 284 | — |

- Walker = object **60** (`wanderer`), door lamp = **25**. Ticks 101–130: 9 whole-cell jumps (21 frames with zero shift), median 320 walker cells. Red coat 4.4 % raw, 4.3 % after shift; whole walker 7.6 % / 7.3 %; 0 far cells (`r12-coat.txt`). Matches the R11 numbers.
- Door lamp, zoom 30·1.005^k: post 3–4 cells above the base; widest cage row 14 → 15 → 16 one cell at a time (`r12-thin.txt`). Matches.
- World-fixed far cells changed over 30 frames: static 0, pan x 5, pan y 1; none changes 3 or more times (`r12_track.py`).

## Frame statistics at tick 120, 240×96 (`r12_stats.py`, `r12_sep.py`)
| Measure | lantern-lane | hill-corner |
|---|---|---|
| median fg luma | 81.8 | 77.8 |
| ground object share | 39.3 % | 41.9 % |
| house body share (+ separate roof entity) | 21.8 % (+3.7 %) | house-a 17.2 % + house-b 16.8 % (+5.2 %) |
| `:` and `;` share of glyphs | 40.0 % | 37.8 % |
| horizontal runs of ≥ 8 equal glyphs | 784, longest 155 (`:` ground) | 768, longest 115 |
| figure cells | wanderer 319 | wanderer 250, lamplighter 258 |
| figure median luma vs 3-cell ring | 107 vs 155 | 118 vs 169; 108 vs 184 |

The figures are darker than what surrounds them: they read as dark blocks against lit ground, not as lit forms.

## R10 findings — fixed or open
| R10 finding | State at demo-vq-6 | Evidence |
|---|---|---|
| R10-1 Medium, hill-corner zoomed out, small figures, dark | **Fixed.** Zoom 15.7, target (7.5, 8.1, 2.0); figures 250/258 cells (R10: 146/156); median luma 77.8 (R10: 61); 0 house cells on the frame edge. New side effect: house-b's turned side wall is a large flat `#`/`*` plane (R12-5). | `r12-stats.txt`, `half-full-hill-corner.png` |
| R10-2 Medium, staff down the body | **Fixed.** In `character` and `lamplighter` the staff is a separate bar beside the coat; the coat is whole. | images |
| R10-3 Low, lantern-lane roof dominates; dark areas | **Partly.** Pines, trees and props fill the former empty areas. The blue roof is still the largest plane in `full` and `house`; top-left of `house` still dark. | images |
| R10-4 Low, probe numbers on old base | **Fixed.** F7 cites c00234c numbers with ids 60/25; my rerun matches (4.4 % / 4.3 %). | `r12-coat.txt` |
| R10-5 Low, "lamp off" stage is the moon | **Fixed, with a gap.** `--light <index|id>` works in Rust, C++, Python; three lamp runs identical. But `--light lamp-door` switches only `lamp-door`; `lamp-door-pool` stays on (R12-6). Report index for hill-corner is wrong (R12-4). | `r12-bind/*-light-*` |
| R10-6 Low, lamp-off test holes | **Fixed.** Pool lookup `.unwrap()`, `assert!(base…[pool].enabled)`, equal light counts. | `git diff demo-vq-5 demo-vq-6 -- crates/omni-scene/tests/scene_samples.rs` |
| R10-7 Low, lamplighter lantern grey | **Partly.** Held lanterns warm (`0000` orange) in `square` and `character`; in `lamplighter` the chest block is still grey-white. | images |

## Morning supervisor check — confirmed or refuted
| Point | My verdict | Evidence |
|---|---|---|
| F2 NOT PASSED by real reference comparison | **Confirmed on the engine side.** I cannot see the reference, so I confirm only the gaps visible in this build: (a) character blockiness — coats are solid `XXXX` fields, heads a `ssss/eeee` block with no features, arms and legs are rectangles; (b) repeated glyph fields — `:`/`;` are 38–40 % of all glyphs with runs up to 155 cells, coats `X`, roofs `A/v`, house-b wall `#`/`*`; (c) roof dominance — the blue roof is the largest shape in both layouts' full views and the `house`/`houses` views; (d) weak figure light separation — figures are 50–75 luma darker than their surroundings and carry no rim or form shading. | `r12-stats.txt`, `r12-sep.txt`, images above |
| Python 3.9: `run_scene.py:97` `write_text(newline=)` TypeError | **Confirmed.** Exit 1 under 3.9.6 with my library; the unit suite passes on 3.9 because no test runs `run_scene.main()`. `pyproject.toml` says `requires-python = ">=3.9"`; `Path.write_text(newline=)` exists only from 3.10. | `r12-py39.log`, `r12-py39-tests.log` |
| `.app` automation attach timeout | **Not checked by me** (no GUI driving in a read-only review). It matches the report: real input on the new layouts stays UNVERIFIED. | — |
| dyld failure from a concurrently rewritten target dir | **Confirmed as a build-overlap failure, and I found why it can happen.** My serial runs never failed. `otool -D` shows `libomni_ffi.dylib` has install name `<target>/release/deps/libomni_ffi.dylib`, and `test_omni` links that absolute `deps/` path, so the `-rpath` in `build.sh` is never used. Any cargo rebuild that replaces `deps/`, or moving the binaries, breaks the C++ programs (R12-3). | `otool -L r12-target/cpp/test_omni` |

## Findings at demo-vq-6
Severity: **High** = a claim or status is wrong. **Medium** = a real gap the report should state or fix. **Low** = wording or small reproducibility.

### R12-1 — High (F2 status) — F2 must now read FAIL, not "UNVERIFIED, waiting for the supervisor"
- `acceptance.md` F2 and `visual-gap.md` say F2 stays UNVERIFIED "until the supervisor compares this build". The supervisor has now compared c00234c with the reference and wrote "F2: NOT PASSED".
- The report's own status set is PASS/FAIL/BLOCKED/UNVERIFIED. With a real comparison that finds material gaps, F2 is **FAIL** for demo-vq-6.
- Fix: set F2 = FAIL, link the morning README, copy its gap table into `visual-gap.md`, and say which gaps the next slice targets.

### R12-2 — Medium (F5) — real Python example fails on a declared-supported Python
- `run_scene.py:97` uses `write_text(..., newline="")`, which needs 3.10+. `requires-python = ">=3.9"`, and `/usr/bin/python3` here is 3.9.6.
- F5 asks for an "executed scene example". It runs on 3.12 only. The README says only 3.12 was verified, but the package metadata promises 3.9.
- Fix: use `open(..., "w", encoding="utf-8", newline="")` (or raise `requires-python` to 3.10), and add one test that runs `run_scene.main()` into a temp dir.

### R12-3 — Medium (F4 delivery) — C++ binaries are bound to cargo's internal `deps/` path
- `otool -D libomni_ffi.dylib` = `…/release/deps/libomni_ffi.dylib`; `test_omni`, `c_smoke`, `scene_example` load that absolute path.
- So the rpath is dead; a rebuild of the target dir (the morning dyld abort) or moving the library breaks them.
- Fix: set `-install_name @rpath/libomni_ffi.dylib` (cdylib link arg or `install_name_tool -id` in `build.sh`). This is not a renderer defect.

### R12-4 — Low (F6 wording) — hill-corner `lamp-square` index is 5, not 6
- `acceptance.md` F6 R11 table and `r11-evidence/README.md` say `lamp-square (6)` at c00234c. content5 removed a light; at c00234c the effects header is `light5` (index 6 was at 9686cf1). The id lookup did the right thing; the text is stale.
- The F6 "moved → lamp-off" counts (7116 / 6864 / 5070 / 21056) are from 9686cf1. At c00234c they are 6222 / 6013 / 6679 / 20473. The table is labelled 9686cf1, so this is only a note.

### R12-5 — Medium (F2) — hill-corner house-b side wall is a large flat glyph field
- Turning house-b 45° shows one long side wall: a grey `#####`/`*****` plane with a single lit window; by eye it is most of the lower half of house-b (house-b object = 16.8 % of the frame). The roofs of both houses are still larger than the walls, and the houses meet at the lower walls behind the square (`houses` view, as the integrator noted).

### R12-6 — Low (F6 scope) — `--light lamp-door` leaves the door pool on
- The lamp-off scene variant turns off `lamp-door` and `lamp-door-pool`. The binding lamp stage switches one light, so 602 glyph cells still differ from the lamp-off scene at the same tick (`lamp-door` off via bindings vs `lantern-lane-lamp-off` moved; base vs lamp-off scene = 1365).
- Parity is still valid. The report should not call this stage "the door lamp off" without saying the pool stays lit.

### R12-7 — Low (test coverage) — Python tests never run the example's `main()`
- `test_engine.py` and `test_parity.py` import helpers from `run_scene` but never execute `main()`, which is why R12-2 passed CI on 3.9.

## F2 gap table (FAIL by the supervisor's comparison; my notes are engine-side only)
| Dimension (visual-gap.md / morning note) | What I saw in demo-vq-6 | Gap now |
|---|---|---|
| Silhouette/detail: steep roof, repeated arched warm openings, thin rails/posts, vegetation | Steep shingled roofs, chimneys with glow, lit dormers, arched `MMMM` windows, terrace posts and rails, pines, round trees, hedges with flowers, bench, crates, fence. hill-corner: two houses, tree between, nothing cut at the frame edge. | Roofs are the largest shapes in both layouts (R10-3, morning); house-b side wall a flat `#`/`*` slab (R12-5); houses touch at the lower walls; arches small at default zoom. |
| Character: hat rim, clothing contour, limbs, held object, poses | Hat with brim, pale face rows, red/blue coats, staff beside the coat (R10-2 fixed), warm held lantern, legs change pose (`close-60-65`). Figures 250–320 cells. | Bodies are assembled rectangles: coat = solid `X` block, head = `s/e` block without features, no hands, no tapered hem or rounded brim (morning "blockiness"); lamplighter crown a wide grey disc; chest block grey in `lamplighter` (R10-7). |
| Surface glyph material | Roof `A/v/^` with `I` courses, walls `#*N`, windows `M`, timber `]|`, foliage `&%8`, path `+=-`. Static surfaces exact. | Repeated fields: `:`/`;` 38–40 % of glyphs, ground runs up to 155 cells; coat, roof and wall fields of one glyph flatten form (morning). |
| Light/occlusion: warm openings on cold scene, bright form separation on figures | Warm windows, dormers, chimney glow on cold blue roofs; warm door wall and pool; lamp off/blocked differ as intended (stills byte-identical to R11). | Figures 50–75 luma darker than their surroundings; no rim or form shading; lantern-lane at the 8-light cap (morning: a constraint, not an exemption). |
| Composition | Dark empty areas much smaller; hill-corner reads as two houses round a lit square. | Roof masses dominate the hierarchy; top-left of `house` dark; figure small relative to roofs in full views. |
| Continuous stability | 720/180 frames identical to R11; pan residue median 31 / 25.5; 0–5 far cells change; thin parts steady; shadow moves with the body. | Walker still steps in whole cells (9 jumps per 30 frames). The supervisor played the mp4 (morning) but did not judge gait, foot contact or flicker frame by frame. |

## F1–F8 status
| ID | Report | My verdict | Why |
|---|---|---|---|
| F1 | PASS | PASS | four checks reproduced (249 passed, 1 ignored); engine source unchanged since demo-vq-5, where R10 confirmed no colour framebuffer and no scene-name branch; my greps repeat that result |
| F2 | UNVERIFIED | **FAIL** | supervisor's real comparison: NOT PASSED; engine-side gaps confirmed above (R12-1) |
| F3 | UNVERIFIED | UNVERIFIED | both layouts render from the same libraries/schema; real input on the new layouts not verified, `.app` attach timed out (morning) |
| F4 | PASS | PASS, with R12-3 | `build.sh` 14460 checks, 0 failures, C11 smoke OK; binaries depend on the `deps/` install name |
| F5 | PASS | PASS on CPython 3.12 only (R12-2) | 34 tests OK on 3.12 and 3.9; the real example fails on 3.9, which the package declares as supported |
| F6 | PASS | PASS | nine runs identical, same sha256 as R11; set_input alone 503 cells, `ids [36]`; index text stale (R12-4); pool stays on (R12-6) |
| F7 | UNVERIFIED | UNVERIFIED | correctness/release PASS; visual now FAIL via F2; real input not verified |
| F8 | PASS | PASS | `git ls-remote` 08:56:51Z: tag demo-vq-6 → c00234c, `delivery/demo-vq-6` 6c52a76; origin `main` 52da712 (unchanged; documented as an owner step) |

## Targeted checks (steer from chat-16, 09:00 UTC)

### 1 — core6 top-8 light selection: no visible pops in my test (on an uncommitted snapshot)
- **State:** `wt/vq-core6` has no commit beyond ca23d68 (`git log` 09:11Z). I tested the working diff read-only: `git -C .worktrees/vq-core6 diff > r12-core6.diff` (~09:02Z), applied with `patch -p1` to a `git archive ca23d68` export in `.local/review/r12-core6/`. The diff kept changing (`r12-core6-0911.diff`: `shading.rs` form/tone changed), but the `light.rs` part is the same in both, so the selection logic I tested is current at 09:11Z. **Re-run on the core6 commit when it exists** (commands below).
- **Code:** `light.rs` `irradiance_with`: `MAX_LIGHTS` 8 → 32, `MAX_LIGHTS_PER_HIT = 8`; for each hit, every light with `amount = intensity·falloff·ndotl > 0` goes in, sorted by amount (ties by index), the top 8 get shadow rays. The ranking uses only the hit and the lights, so a static surface under static lights picks the same set every frame.
- **Why pops stay small (analysis):** the top-8 *sum* of continuous amounts is continuous: where lights 8 and 9 swap, their amounts are equal. A jump can come only from what differs between them at that point: (a) one is shadowed and the other not, (b) different hue at equal amount. So pops appear only where more than 8 lights reach a point and those two lights differ in shadow or colour.
- **Test** (`r12_many.py`, `r12_many_cmp.py`, `r12-many.txt`): lantern-lane plus 4 extra shadowed lights in blue, green, red and pale yellow around the walker's route (12 lights). Same scene, two builds of the snapshot: A = top 8 (as written), B = `MAX_LIGHTS_PER_HIT = 32` (all lights; my local edit in the export only). Through the Python binding, 240×96:
  - E1, walker moving, static camera, ticks 60–180 (121 frames).
  - E2, tick 120, light index 8 (`x1`, blue) ramped 0.2 → 3.0 over 61 renders, so its strength crosses the other lamps'.

| Measure | E1 walker | E2 light ramp |
|---|---|---|
| A vs B, same frame: glyph cells that differ | 1 / 3 / 7 (min/med/max) | 0 / 0 / 4 |
| A vs B, same frame: cells with fg luma differing > 8 | 0 | 0 / 0 / 2 |
| A frame-to-frame glyph changes, non-walker | 0 / 8 / 64 | 0 / 5 / 19 |
| "pops": glyph changes in A that B does not have | max **3** per frame, in 15 of 120 frames | max **3** per frame, in 11 of 60 |
| luma jumps in A (> 16) where B moves < 4 | **0** | **0** |

- **Verdict:** the cut-off is active (A ≠ B in 1–7 cells) but produces at most 3 extra glyph flips in a frame and no colour jump. I did not view these frames as images; these are cell counts only. Not covered: a light that *moves* (the ABI cannot move one), pan/zoom across a cut-off seam, scenes with more than 12 lights.
- **To re-run on the commit:** `git archive <core6-commit> | tar -x -C .local/review/r12-core6b`, then in that dir `CARGO_TARGET_DIR=../r12-target cargo build --release --locked -p omni-ffi`, copy `release/libomni_ffi.dylib` to `r12-core6-libA.dylib`; set `MAX_LIGHTS_PER_HIT` to 32 in the export, build again, copy to `…libB.dylib`; `python3 r12_many.py r12-core6-libA.dylib`, same for libB, then `python3 r12_many_cmp.py` (paths in the scripts point at `r12-core6/`; change them to the new dir).

### 2 — Case B yaw: `mark_threshold` mixes object-space position with a world-space normal
- **Where** (core6 working tree, 09:11Z line numbers): `crates/omni-core/src/shading.rs:168` picks `p = hit.local` for `Anchor::Object` (asset-local rest-pose point, `surface.rs:437`: `local: part.offset + part.rotation * p_local`). `shading.rs:203` calls `mark_threshold(p, hit.normal, …)`. `hit.normal` is **world space** (`surface.rs:27` doc "Outward unit normal, world space"; `surface.rs:432` `normal: (f.rot * c.normal)`, where `f.rot` includes entity yaw and pose).
- In `mark_threshold` (`shading.rs:418`): `up = Vec3::Z - n * n.z` (line 443) and `phase = pp.dot(slope)` (line 448). `slope` is world, `pp` is object-local. Under a yaw R, the horizontal part of `slope` turns with R but `pp` does not, so the stripe phase on any sloped face (roof, coat, hat brim) changes as the object turns: **the marks swim on a turning vehicle.** Upright faces are safe only by luck (their slope is world Z, which yaw keeps). The `n.z.abs() > 0.9` flat test is yaw-safe but not safe for pitch or roll, and rigged limbs already use posed world normals with rest-pose points.
- Today this already applies to static yawed assets: hill-corner `house-b` and `house-b-roof` have `yaw_deg: 45`, so their roof stripes are computed against a slope turned 45° from the roof's own. They do not swim (static), but they do not follow the roof pitch as the comment claims.
- `texture_raw` (`shading.rs`, `let across = match self.anchor`) already avoids this with `p.x + p.y` for object anchors, and says why; `mark_threshold` does not.
- **The freeze must say:** every texture and mark function takes the point and the normal in the **same frame**: for `Anchor::Object`, the asset-local rest-pose normal (add e.g. `SurfaceHit::local_normal = part.rotation * c.normal`, no entity yaw, no pose); for `Anchor::World`, the world normal. The light, form and rim terms keep the world normal. One test: render an object-anchored sloped part at yaw 0 and at yaw θ with the camera turned by the same θ around it; the glyph pattern on the part must be equal.

Not checked: the reference reel; real keyboard/mouse; the `.app`; mp4 playback; terrace, `full-f121`, lamp-off/-blocked, pan-y and zoom tiles by eye; other OS/CPU; a fresh clone. Performance NOT MEASURED, by user decision.
