# Engine delivery — acceptance (F1–F8)

Written by the integrator (Kiro Crew chat-17, claude-opus-5.5), 2026-12-03
(time = this file's commit time). This is the integrator's claim; an independent reviewer checks it
next. The criteria are in `.kiro/specs/engine-delivery/requirements.md`.

- **Latest tag:** `demo-vq-8` → `ee41f6f82992cb000032045d6a61a602731219fe` (R14; see
  "R14" below). Before it `demo-vq-7` → `77dbb2c95a48aaf45e75bb532297196b8d7e67ec` (R12).
  F1, F4–F6 cite R14 runs there; the visual rows below still describe demo-vq-6
  unless marked R12 or R14.
- **Build judged:** `c00234cfb772bc277248053c54ea89dfe6324f5c`, annotated tag
  `demo-vq-6` (R11, 2026-12-04; see "R11" below). Before it: `16fd8c9`, tag
  `demo-vq-5` (R9). The earlier stable tags `demo-vq-1` → `3c98384`,
  `demo-vq-2` → `65a8108`, `demo-vq-3` → `e1c13b9`, `demo-vq-4` → `19ad5f6`
  and `demo-vq-5` → `16fd8c9` are unchanged. The report commits come after the
  tag and change docs only. F1–F7 below cite the c00234c run and
  `r11-evidence/` first; older runs are kept as history. R11 changed assets
  (content5) and the binding parity scripts (`--light`), not the core renderer.
  R9 changed the core renderer (core5: shadow and body light follow the snapped
  figure, view-facing normal on thin bars; `render.rs`, `surface.rs`,
  `light.rs`, 2 new tests).
- **Platform actually run:** macOS 26.6 (Darwin 25.6.0) arm64, Apple M2 Pro,
  rustc 1.95.0, Apple clang 21.0.0, CPython 3.12.8. No other OS, CPU or
  low-spec machine was run.
- **Performance:** NOT MEASURED, by user decision. This is not a failure.
- **Statuses used:** PASS, FAIL, BLOCKED, UNVERIFIED.

## Summary
| ID | Status |
|---|---|
| F1 Rust native-character engine | PASS |
| F2 Visual quality comparable to reference | **FAIL** for demo-vq-6 (supervisor, R12-1) and demo-vq-7 (R13 review, R13-2); demo-vq-8 not compared with the reference, stays FAIL |
| F3 Reusable assets, two layouts, pan/zoom/reset | UNVERIFIED (engineering PASS; real input observed on hill-corner 77dbb2c only; UNVERIFIED on the demo-vq-8 ee41f6f apps) |
| F4 C++ binding | PASS |
| F5 Python package | PASS |
| F6 Rust/C++/Python consistency | PASS |
| F7 Integrated stable version verified per dimension | UNVERIFIED (correctness/release PASS; visual FAIL via F2; mp4 playable with motion seen, no no-flicker pass; real input open) |
| F8 Delivery recorded, stable demo available | PASS (tags and delivery branch on origin; origin main fast-forward optional) |

## F1 — Rust native-character engine: PASS
- **Pipeline:** each character cell casts its own ray.
  `crates/omni-core/src/render.rs` and `surface.rs` turn the hit into a
  `SurfaceHit`, then `light::irradiance`, then `ProcMaterial::shade`, and
  write the result into the `CharacterFrame`. No 3D colour framebuffer is
  built. The rules are in ADR 0005 (`docs/adr/0005-visual-geometry-composite-primitives.md`).
- **Collision and visual are separate:** `World::visual_bounds` against
  `Entity.aabb`. Tests: `crates/omni-core/tests/api_shape_v2.rs` and
  `visual_geometry.rs` (an overhang outside the collision box renders).
- **Regressions:** `cargo test --workspace --locked` gives 249 passed, 0 failed, 1 ignored (the timing bench) at c00234c
  (R11) and at 16fd8c9 (R9). Earlier: 247 at 19ad5f6 (reproduced by the R8 review), 243 at e1c13b9, 236 at 65a8108.
  The round-1 goldens in `crates/omni-scene/tests/golden/` are unchanged. The
  courtyard `--dump-png` frame 1 is byte-identical to the pre-round-2 smoke run
  (see the execution log).
- **Rust examples:** `cargo run --release -p omni-core --example visual_probes -- <dir>`
  (output in `docs/reports/visual-quality-prototype/probes/`) and
  `examples/render_scene.rs`.

## F2 — Visual quality comparable to reference: FAIL (demo-vq-6 and demo-vq-7)
- **2026-12-04 supervisor comparison:** the supervisor reopened the reference
  and viewed R11's `full-lantern-lane`, `full-hill-corner` and
  `views-lantern-lane/character-f90`: **NOT PASSED**
  (`morning-2026-12-04/README.md`). The R12 review confirms the engine-side
  gaps (`r12-review.md`, R12-1). So F2 is **FAIL** for demo-vq-6, not
  UNVERIFIED. The five gap rows (character silhouette, material and form,
  architecture/composition, lighting, animation) and the slice working on
  each are in `visual-gap.md`, "F2 = FAIL for demo-vq-6".
- **Supervisor midday (2026-12-04, `supervisor-2026-12-04-midday.md`): F2
  stays FAIL.** demo-vq-7 is dark and its figures flat. content9 (45a4d71)
  improved brightness and figure separation, but the coats still show large
  bracket-glyph fields. The Case B cars read as cars, but a static scene is not
  follow or moving-light acceptance (B2/B3 open).
- **demo-vq-7 (77dbb2c): F2 = FAIL as well** (R13 review, `r13-review.md`,
  R13-1/R13-2). It adds content6 (figure form, strand coat material, graded
  slate, lower roof share), content8 (house side wall broken up, wider house
  gap) and core6 (form shading, outlines, object-frame marks, 32-light budget).
  Measured at tick 120 (R13): roofs shrank but are **not** smaller than the
  walls: blue roof / other house cells 1.86 → 1.26 (lantern-lane), 1.82 →
  1.48 (hill-corner house-b), 1.34 → 0.89 (house-a only). Median fg luma fell
  81.8 → 66.4 (lantern-lane, −15.4) and 77.8 → 58.0 (hill-corner, −19.8);
  figures stay darker than their 3-cell ring (103 vs 134, 110 vs 125, 104 vs
  162). No reference comparison of demo-vq-7 has been made.
- The supervisor viewed the reference: `visual-gap.md`.
- The integrator viewed this build: `r3-evidence/README.md`, which also says
  which files were opened. The integrator's notes are in `visual-gap.md`
  under "R3 integrator observations".
- R5 (demo-vq-3): the integrator viewed this build, see `r5-evidence/README.md`
  and "R5 integrator observations" in `visual-gap.md`.
- R11 (demo-vq-6, build judged): `r11-evidence/README.md` and "R11 integrator
  observations" in `visual-gap.md`. Both full stills, all nine named views and
  all six consecutive tiles were opened. The R10 gaps addressed by content5:
  larger hill-corner figures with no eave at the frame edge (R10-1), the staff
  beside the coat (R10-2), dark areas filled in lantern-lane (R10-3, roof still
  the largest plane), warm lantern flames (R10-7, the lamplighter chest block
  still grey in its own view). New open gap: no warm rim light on figures
  (lantern-lane is at the 8-light cap).
- R9 (demo-vq-5): `r9-evidence/README.md` and "R9 integrator
  observations" in `visual-gap.md`. Every still except lamp-off/-blocked, all
  nine named views and all six consecutive tiles were opened. The R8 gaps
  addressed by content4/core5: smaller brims with lit heads and faces (R8-2),
  hill-corner houses apart (R8-3), lamp pools and worn patches (R8-6), shadow
  and body light move with the snapped walker (R8-1). Still visible: large dark
  empty areas in zoomed and full views, the walker's own staff splitting its body in close views (R10-2;
  first written as "a thin post").
- R7 (demo-vq-4): `r7-evidence/README.md` and "R7 integrator
  observations" in `visual-gap.md`. Gaps the R8 review lists: whole-cell walker
  steps (R8-1), oversized hats with no head or face (R8-2), roofs dominate and the
  hill-corner houses merge (R8-3), faint ground pools (R8-6).
- (Superseded 2026-12-04: the supervisor's comparison made F2 FAIL, see the top of this section.)

## F3 — Reusable assets, two layouts, fixed oblique pan/zoom/reset: UNVERIFIED
**Engineering: PASS**
- Original asset libraries are in `assets/models/*.json` (sources in
  `assets/models/README.md`).
- Two layouts use the same libraries and schema v2: `assets/scenes/lantern-lane.json`
  and `assets/scenes/hill-corner.json`. Images at c00234c: `r11-evidence/out/full-*.png`.
  Earlier: `r9-evidence/out/full-*.png`, `r7-evidence/out/full-*.png` (the R8 review reproduced them byte for
  byte), `r3-evidence/out/full-*.png`.
- No engine branch looks at a scene name.
- Old scenes load: v1 scenes load unchanged. Tests: `crates/omni-scene/tests/scene_v2.rs`
  (a v1 file using a v2 field is refused), `scene_samples.rs` and the v1 goldens.
- Pan, zoom and reset paths are tested by scripts: `dense-lantern-lane.mp4`
  (input script) and the desktop tests.

**Real input on the new layouts: UNVERIFIED.**
- Morning check (2026-12-04): automation attach to the new-layout `.app`
  timed out twice, so keyboard, wheel, resize, controlled movement and Esc
  were not tested (`morning-2026-12-04/README.md`).
- display2 (merged a3b1b3f, 242f833, 39eec66): per-build bundle id
  `dev.omni-ascii-engine.<scene>.g<sha>`; slow v2 frames now leave the main
  thread idle between redraws (the likely attach cause). Diagnosis in
  `r12-display/README.md`.
- Candidate-bundle evidence only (supervisor via CUA, about 09:15 UTC, on
  `Omni hill-corner c3e4f89.app` built from `wt/vq-display2` before content6;
  `r12-display/README.md` follow-up): attach succeeded; Right arrow pans
  (observed); wheel down 2 pages then `-` twice shrinks to a tiny centre view
  (observed, the two not isolated); `R` restores the default (observed);
  Escape exits (observed). Still UNVERIFIED: wheel alone, `-` alone, drag
  resize, IJKL movement, and every check on the integrated build. This is not
  a PASS for the integrated build.
- **Integrated build, hill-corner only (supervisor via CUA, 2026-12-04 midday,
  `supervisor-2026-12-04-midday.md`):** app
  `target/macos/Omni hill-corner 77dbb2c.app`, executable sha256
  `e9edfbe1…731bb17` (matched independently to the R12 record). Observed:
  `-` alone zooms out; wheel up 0.1 page alone zooms in; `R` resets; Left
  pans; holding `L` for 3 s moves the blue-coat lamplighter with a walk gait;
  dragging the bottom-right corner from 2640×2100 to 2056×1556 keeps the full
  view; Esc quits (the id is gone from the app inventory). Scope: this
  hill-corner 77dbb2c build only. Lantern-lane, case-b, later builds (incl.
  45a4d71 and successors), other movement directions and collision paths stay
  UNVERIFIED.
- **Latest integrated apps (demo-vq-8, ee41f6f):** `Omni hill-corner ee41f6f.app`
  and `Omni case-b-drive ee41f6f.app`; path, executable sha256 and bundle id in
  "R14" below. Real input on both: **UNVERIFIED for this build** (no OS key,
  mouse, resize or Esc check has been run on ee41f6f). In the case-b-drive app the
  cars stand at their start poses; the desktop has no pose-target driver.
- The 77dbb2c app record stays in "R12" below; its result above counts for 77dbb2c only.

**Old courtyard results (do not count for the new layouts):** quoted only from the supervisor's observation on the native
.app (courtyard scene, display build 8a9f497):
- arrow-key pan: PASS as observed
- `=` zoom ×2: PASS as observed
- `R` reset: PASS as observed
- mouse wheel, window resize, Esc and continuous video: UNVERIFIED
- real input on the new layouts: UNVERIFIED

V6 notes: `docs/reports/visual-quality-prototype/evidence/v6/notes.md`.

## F4 — C++ binding: PASS
- **Files:** C header `bindings/cpp/include/omni.h`, move-only RAII wrapper
  `bindings/cpp/include/omni.hpp`, example `bindings/cpp/examples/scene_example.cpp`,
  tests `bindings/cpp/tests/test_omni.cpp` and `c_smoke.c`.
- **Build and test at c00234c (demo-vq-6, build judged):** `bindings/cpp/build.sh`
  exits 0 and reports "14460 checks, 0 failures" in each of the nine parity runs;
  the C11 smoke test passes. Log: `r11-evidence/bindings-c00234c/run.txt`.
  The same result at 16fd8c9 (`r9-evidence/bindings-16fd8c9/run.txt`), 19ad5f6, e1c13b9 and
  65a8108: `r7-evidence/bindings-19ad5f6/run.txt` (reproduced by the R8 review),
  `r5-evidence/bindings-e1c13b9/run.txt`,
  `r3-evidence/bindings-65a8108/run.txt`.
- **Frozen library (R12-3, fc78ebe):** cargo gives `libomni_ffi.dylib` the
  install name `target/release/deps/libomni_ffi.dylib`, so before R12 the C++
  programs loaded that path and a concurrent rebuild could remove it (the
  morning dyld abort, `morning-2026-12-04/parallel-dylib-failure.log`).
  `build.sh` now copies the library to `$OMNI_FROZEN_LIB_DIR` (default
  `target/cpp/lib`), sets its id to `@rpath/libomni_ffi.dylib`, re-signs it,
  and links with an rpath to that copy. `otool -D` on the copy and `otool -L`
  on `test_omni`, `c_smoke`, `scene_example` show `@rpath/libomni_ffi.dylib`.
  With both `target/release` copies removed, `test_omni`, `parity.sh` and the
  Python example still ran (`r12-evidence/frozen-lib-removed-target.txt`).
- **ABI:** version 1. The `OmniCell` size and offsets are checked.
- **Limit (R4 review F4):** `build.sh` runs `test_omni` and `c_smoke` on
  `assets/scenes/spatial-test.json` (v1) only. The C++ path on v2 scenes
  (external asset libraries, lights) runs only through `bindings/cpp/parity.sh`
  (see F6).
- **Error and ownership checks:** invalid path, JSON, index and arguments,
  too-small buffers, move, destroy, and use after move. See
  `ffi-cpp/README.md` and `ffi-cpp/` (worker run at 8f989c3, same ABI).
- **ABI code:** `crates/omni-ffi/src/lib.rs`, `catch_unwind` at every entry,
  no `OMNI_E_UNIMPLEMENTED` reachable. ADR 0006 replaces the status of ADR 0004.

## F5 — Python package: PASS
- **Package:** `bindings/python` (ctypes over the same `libomni_ffi`).
- **Real `pip install -e` and import:** `python/commands.log`. Platform:
  `python/environment.txt`.
- **Tests at c00234c (demo-vq-6, build judged):** `python3 -m unittest discover -s bindings/python/tests`
  ran 34 tests, all OK, 0 skipped (R11 added `LightChoice`; log
  `r11-evidence/bindings-c00234c/checks.txt`, 07:47 UTC). At 16fd8c9: 33 tests OK. This covers errors, `NotFound`, close twice,
  use after close and the context manager. Log: `r9-evidence/bindings-16fd8c9/run.txt`.
  The same result at 19ad5f6, e1c13b9 and 65a8108: `r7-evidence/bindings-19ad5f6/run.txt`
  (reproduced by the R8 review), `r5-evidence/bindings-e1c13b9/run.txt`,
  `r3-evidence/bindings-65a8108/run.txt`.
- **Example:** `bindings/python/examples/run_scene.py`, outputs in `python/<scene>/`.
- **Python 3.9 (R12-2, R12-7; fixed in fc78ebe):** at c00234c the example
  failed on the system CPython 3.9.6 (`Path.write_text(newline=)` is 3.10+;
  `pyproject.toml` says `>=3.9`). It now writes with `open(newline="")`. New
  `tests/test_example.py` runs the example as a script under the test
  interpreter (lantern-lane, `--light lamp-door`) and checks every frame file.
  It fails on 3.9.6 before the fix and passes after; 35 tests OK on 3.9.6 and
  3.12.8 (`r12-evidence/python39-*.txt`, `python312-tests.txt`).

## F6 — Rust/C++/Python consistency: PASS
The check is `bindings/python/parity3.sh <scene> <out> 60`. It
compares the frame size and every cell's glyph, fg, bg, object and depth bits,
plus the text.

**R11, at c00234c (demo-vq-6, build judged), 2026-12-04 06:56:12–07:17:24 UTC**
(`r11-evidence/bindings-c00234c/`):

| Scene | `--light` | Result |
|---|---|---|
| hill-corner | — (0, `moon`) | all 21 files identical; controlled lamplighter `ids [36]`; set_input alone changes 503 cells; Python `moved.txt` = `omni-cli --move` render byte for byte |
| lantern-lane | — | all 21 files identical |
| lantern-lane-lamp-off | — | all 21 files identical |
| lantern-lane-lamp-blocked | — | all 21 files identical |
| spatial-test | — | all 15 files identical |
| v2-uses fixture lantern | — | all 21 files identical |
| lantern-lane | `lamp-door` (3) | all 21 files identical |
| lantern-lane-lamp-blocked | `lamp-door` (3) | all 21 files identical |
| hill-corner | `lamp-square` (5; was 6 at 9686cf1, content5 removed a light; R12-4) | all 21 files identical |

**R9, at 16fd8c9 (demo-vq-5), 2026-12-04 04:29:49 UTC**
(`r9-evidence/bindings-16fd8c9/`):

| Scene | Result |
|---|---|
| hill-corner | all 21 files identical; controlled lamplighter `ids [36]`; set_input alone changes 332 cells (start → moved: 1271, includes the waypoint walker); Python `moved.txt` = `omni-cli --move` render byte for byte |
| lantern-lane | all 21 files identical |
| lantern-lane-lamp-off | all 21 files identical |
| lantern-lane-lamp-blocked | all 21 files identical |
| spatial-test | all 15 files identical |
| v2-uses fixture lantern | all 21 files identical |

**R7, at 19ad5f6 (demo-vq-4), 2026-12-04 02:35:48 UTC**
(`r7-evidence/bindings-19ad5f6/`; the R8 review got the same sha256 lines):

| Scene | Result |
|---|---|
| hill-corner | all 21 files identical; controlled lamplighter `ids [36]`; set_input alone changes 518 cells (start → moved: 1861, includes the waypoint walker); Python `moved.txt` = `omni-cli --move` render byte for byte |
| lantern-lane | all 21 files identical |
| lantern-lane-lamp-off | all 21 files identical |
| lantern-lane-lamp-blocked | all 21 files identical |
| spatial-test | all 15 files identical |
| v2-uses fixture lantern | all 21 files identical |

**R5, at e1c13b9 (demo-vq-3), 2026-12-04 01:03:59 UTC:**

| Scene | Result |
|---|---|
| hill-corner | all 21 files identical; controlled lamplighter `ids [25]`; set_input alone changes 486 cells (start → moved: 1875, includes the waypoint walker) |
| lantern-lane | all 21 files identical |
| lantern-lane-lamp-off | all 21 files identical |
| lantern-lane-lamp-blocked | all 21 files identical |
| spatial-test | all 15 files identical |
| v2-uses fixture lantern | all 21 files identical |

Also in `r5-evidence/bindings-e1c13b9/run.txt`: `bindings/cpp/build.sh` exit 0
(14460 checks, 0 failures) and the Python suite, 33 tests OK.

**R3, at 65a8108 (demo-vq-2):** lantern-lane and hill-corner all 21 files
identical, spatial-test all 15 (`r3-evidence/bindings-65a8108/`).
Cell-change effects for each stage are in `effects-*.txt`.

The scenario changes the output as expected:
- light 0 off and on change cells. In lantern-lane and hill-corner light 0 is
  `moon`, so the default lamp stages switch the moon, not a lamp (R10-5). The
  binding scripts now take `--light <index|id>` (9686cf1). Runs with it, all
  three languages identical per cell (`r11-evidence/bindings-9686cf1/`, 06:15–06:35 UTC):

  | Scene | `--light` | Index | Result | moved → lamp-off |
  |---|---|---|---|---|
  | lantern-lane | `lamp-door` | 3 | all 21 files identical; lamp-on = moved | 7116 cells |
  | lantern-lane-lamp-blocked | `lamp-door` | 3 | all 21 files identical; lamp-on = moved | 6864 cells |
  | hill-corner | `lamp-square` | 6 | all 21 files identical; `ids [36]` | 5070 cells |
  | lantern-lane (default) | — | 0 (`moon`) | all 21 files identical | 21056 cells |

  The six default runs give the same sha256 lines as R9. These counts are at
  9686cf1; at c00234c the R12 review measured 6222 / 6013 / 6679 / 20473.
  Scope (R12-6): the binding lamp stage switches one light. `--light lamp-door`
  turns off `lamp-door` only; `lamp-door-pool` stays on, so this stage is not
  the same frame as the `lantern-lane-lamp-off` scene (which turns off both;
  602 glyph cells still differ at the same tick).
- pan and zoom change cells
- reset restores the frame

Movement through `set_input` was shown on spatial-test only in R3 (R4 review
F6-1). R5 closes it: content2 added the controlled lamplighter to hill-corner,
and parity3 at e1c13b9 drives it through `set_input` in all three languages
(`effects-hill-corner.txt`: `ids [25]`), identical per cell. The
`start -> moved: 1875` count also includes the waypoint walker; set_input alone
(same tick, move vs no move) changes 486 cells (R6 review R6-5). At 19ad5f6
content3 renumbered the scene: the lamplighter is `ids [36]` and set_input alone
changes 518 cells; at 16fd8c9 the ids are unchanged and set_input alone
changes 332 cells; at c00234c (content5) the ids are unchanged and set_input
alone changes 503 cells. Lantern-lane still has no controlled entity (`ids []`); its "moved" stage
is the waypoint walker. Plan item 1 of `binding-review-plan.md` is now met on a
v2 scene. The bindings call the Rust core; no
renderer is reimplemented. The supervisor's bar is `binding-review-plan.md`.

## F7 — Integrated stable version, dimensions verified separately: UNVERIFIED
| Dimension | Status | Evidence |
|---|---|---|
| Correctness | PASS | four checks at c00234c: fmt, clippy OK, 249 passed, 0 failed, 1 ignored (`r11-evidence/bindings-c00234c/checks.txt`). Same at 16fd8c9. At 19ad5f6: 247 passed (reproduced by R8) |
| Release build | PASS | same |
| Visual: continuous playback (morning check, c00234c) | UNVERIFIED (mp4 playable, motion visible; **not** a no-flicker pass) | The supervisor played `r11-evidence/out/dense-lantern-lane.mp4` in QuickTime from 0 to its 12 s end and replayed from 4 s: character pose/position and camera translation visibly change (`morning-2026-12-04/README.md`). Sampled screenshots only; the close-character movie and every transition were not reviewed; flicker, judder and gait are not judged. |
| Real input, integrated hill-corner 77dbb2c (supervisor, midday) | observed for this build only: `-` zoom out, wheel zoom in, `R` reset, Left pan, `L` held moves the lamplighter with a walk gait, corner-drag resize keeps the full view, Esc quits (F3). Not a PASS for other layouts, later builds or all movement/collision paths | `supervisor-2026-12-04-midday.md` |
| Real input, integrated build | UNVERIFIED (outside the scoped hill-corner 77dbb2c result above); UNVERIFIED for the demo-vq-8 ee41f6f apps (hill-corner, case-b-drive) | candidate-bundle observations only (F3); ee41f6f app records in "R14" below |
| Visual: full view, assets, character close-ups (R11, build judged) | UNVERIFIED (captured; integrator viewed) | `r11-evidence/README.md` lists every file and whether it was opened. Opened by the integrator: both full stills, all nine named views (lantern-lane `full`, `house`, `lamp-door`, `terrace`, `character`; hill-corner `full`, `houses`, `square`, `lamplighter`). Not opened: `lamp-off`, `lamp-blocked` (`lamp-on` is byte-identical to the full still). The staff stands beside the walker's coat; the hill-corner figures are larger and no eave touches the frame edge. Quality judgement stays under F2. |
| Visual: ≥10 s continuous sequence (R11, build judged) | UNVERIFIED (decoded frames viewed; mp4 playback left to the supervisor) | `r11-evidence/out/dense-lantern-lane.mp4`, 720 frames, one camera step per frame 241–541 (`frame-diffs.tsv`). Opened all six consecutive tiles. Residue after undoing the shift: pan x median 31 (R9 35), pan y median 25.5 (R9 36), max 288/244. The walker still moves in whole cells (9 jumps of 168–216 cells in ticks 101–130; 21–42 cells between jumps). Numbers on c00234c (R10 review scripts `r10_coat.py`, `r10_thin.py` rerun at 07:54 UTC; content5 renumbered the walker `wanderer` to entity 60, the door lamp stays entity 25): red-coat glyph change 4.4 % per frame raw, 4.3 % after the whole-cell shift (16fd8c9: 6.2 % / 5.8 %); 0 far cells change; door lamp post 3–4 cells wide above the base at every zoom step k=0..12, widest cage row 14 → 15 → 16 one cell at a time. |
| Visual (R9, superseded): full view, assets, character close-ups | UNVERIFIED (captured; integrator viewed) | `r9-evidence/README.md` lists every file and whether it was opened. Opened by the integrator: both full stills, all nine named views (lantern-lane `full`, `house`, `lamp-door`, `terrace`, `character`; hill-corner `full`, `houses`, `square`, `lamplighter`) and R7's `full-hill-corner` for comparison. Not opened: `lamp-off`, `lamp-blocked` (`lamp-on` is byte-identical to the full still). The hill-corner houses now stand apart with a gap and a tree; in R7 they formed one roof mass. Quality judgement stays under F2. |
| Visual (R9, superseded): ≥10 s continuous sequence | UNVERIFIED (decoded frames viewed; mp4 playback left to the supervisor) | `r9-evidence/out/dense-lantern-lane.mp4`, 720 frames, one camera step per frame 241–541 (`frame-diffs.tsv`). Opened all six consecutive tiles (walk, pan x, pan y, zoom in, zoom out, close). Residue after undoing the shift: pan x median 35 (R7 36), pan y median 36 (R7 36), max 254/227. No thin-post light/dark flip seen on pan y (core5 test: 3 flips → 0, `probes/r9/README.md`). **R8-1 fixed in core5:** the walker is still drawn on whole cells (9 jumps of 158–197 cells in ticks 101–130), but body, shadow and body light now move in the same frame; held frames change 0–40 cells from other animation and frame 129 changes 0. Numbers on 16fd8c9 (R10 review; content4 renumbered the scene: walker `wanderer` entity 45, door lamp entity 25): red-coat glyph change 6.2 % per frame raw, 5.8 % after the whole-cell shift (demo-vq-4: 6.3 % / 4.9 %, so after the shift slightly worse); door lamp post 3 cells wide at every zoom step k=0..12, widest cage row 14 → 16 one cell at a time. Core5's own probe (`probes/r9/README.md`, coat 6.6 % → 5.3 %, entity 43) ran on the pre-content4 base 510b49e, not on the tagged build (R10-4). |
| Visual (R7, superseded): full view, assets, character close-ups | UNVERIFIED (captured; integrator viewed) | `r7-evidence/README.md` lists every file and whether it was opened. Opened by the integrator: full lantern-lane, `house`, `character`, `lamplighter`, `square`. Opened by the R8 review only: `full-hill-corner`, `lamp-door`, `terrace`, lamp on/off/blocked. Opened by nobody: `houses-f121`, both `full-f121`. The R8 review reproduced all stills and named views byte for byte. Quality judgement stays under F2. |
| Visual (R7, superseded): ≥10 s continuous sequence | UNVERIFIED (decoded frames viewed; mp4 playback left to the supervisor) | `r7-evidence/out/dense-lantern-lane.mp4`, 720 frames, one camera step per frame 241–541 (`frame-diffs.tsv`). Pan-y residue after undoing the shift median 36 cells, same as pan x (R6: 152). Numbers on 19ad5f6 (R8 review, new entity ids): door lamp (entity 23) post 3 cells wide at every zoom step k=0..12, widest cage row 14 → 16 one cell at a time; walker (`wanderer`, entity 43) red-coat glyph change 6.3 % per frame raw, 4.9 % after the whole-cell shift (R6 at e1c13b9: 16.3 %). The R7 probe numbers in `probes/r7/` were measured on a23e941 with old ids (9, 29) (R8-5). **Known motion trait (R8-1):** the walker is drawn on whole cells: it holds 2–4 frames, then jumps one column or row (9 jumps in ticks 101–130), while its shadow and lantern light move smoothly, up to half a cell apart. The supervisor judges this in playback. |
| Visual (R5, superseded): full view, assets, character close-ups | UNVERIFIED (captured; integrator viewed) | `r5-evidence/README.md` lists every file and whether it was opened. Opened: both full views, lamp-off, named views `house`, `lamp-door`, `terrace`, `character` (lantern-lane), `houses`, `lamplighter` (hill-corner). Not opened: `lamp-on`, `lamp-blocked`, `full-f121` ×2, `square-f121`. The R4 F7-4 crops are gone: the house is whole and the lamp-door view shows the pool with the walker in it. Quality judgement stays under F2. |
| Visual (R5, superseded): ≥10 s continuous sequence | UNVERIFIED (decoded frames viewed; mp4 playback left to the supervisor) | `r5-evidence/out/dense-lantern-lane.mp4`, 720 frames, every frame, one camera command per frame (`wait 1` after each). Frame diffs: the camera changes on every frame from 241 to 541; a zoom step changes about 1,600 cells. Opened: `consecutive-walk-100-105`, `consecutive-pan-300-305`, `consecutive-zoom-400-405` (six raw consecutive frames each) and both contact sheets: decoded frames viewed. The R6 review also decoded mp4 frames 360–365. The mp4s are yuv420p crf 20, which softens one-cell coloured glyphs, so the PNG frames are the primary evidence. Playback in a player is left to the supervisor (R6-6). Open: thin parts widen under zoom (R6-1), coat glyph churn 16.3 % (R6-2), ground sparkle on vertical pan (R6-3). |
| Visual (R3, superseded): full view, assets, character close-ups | UNVERIFIED (captured; partly viewed) | `r3-evidence/README.md` lists which files were opened; `close-terrace-crates`, `close-lamp-door`, `close-hill-houses` were not opened by the integrator. R4 review F7-4: `close-lamp-door.png` shows no visible light pool and cuts the walker; `close-house.png` is mostly roof plane with windows cut at the bottom edge. Quality judgement stays under F2. |
| Visual (R3, superseded): ≥10 s continuous sequence | UNVERIFIED | `dense-lantern-lane.mp4` (720 frames, every frame) holds 7 s of static camera with the walker, then all pans and zooms batched into **frame 421** and the reset into **frame 481** (the script had no `wait` between camera commands; R4 review F7-1), so it is not continuous camera evidence. Fixed script: `r5-evidence/make_evidence.py` (one step per frame, slow zoom). Open gaps seen by R4: thin parts pop under zoom (F7-2); the walker's coat glyphs reshuffle about 27% of its cells per frame (F7-3). `dense-character-close.mp4`: only the contact sheet viewed. |
| Real keyboard/mouse | UNVERIFIED | only the supervisor results quoted in F3 |

## F8 — Delivery recorded, stable demo available: PASS
**Recorded:**
- tags `demo-vq-1` to `demo-vq-8` with index `demo-index.md`
- `r12-evidence/README.md` (R12 evidence)
- `r11-evidence/README.md` (R11 media index)
- `r9-evidence/README.md` (R9 media index)
- `r7-evidence/README.md` (R7 media index)
- `r5-evidence/README.md` (R5 media index)
- this file and `visual-gap.md`
- `docs/reports/visual-quality-prototype/execution-log.md` and `acceptance.md` (V1–V9)
- `r3-evidence/README.md` (media index)
- run commands in `demo-index.md`

**Remote status (updated 2026-12-03T22:46:50Z; full output in `remote-status.md`):**
- Push to `main` stays blocked for agents by a Kiro Crew safety rule. The same
  commit was pushed as a non-main branch plus the tags:
  `git push origin main:refs/heads/delivery/demo-vq-2 demo-vq-1 demo-vq-2`
  exited 0 at 22:46:20Z.
- `git ls-remote origin` now shows `refs/tags/demo-vq-1` (→ 3c98384),
  `refs/tags/demo-vq-2` (→ 65a8108) and `refs/heads/delivery/demo-vq-2` at b4c9b79.
- Origin `main`, `integration` and HEAD are still at `52da712`.
- The repo stays private and nothing was submitted.

**R14 (2026-12-04T14:54Z):** main (b7d804f) pushed as non-main branch `delivery/demo-vq-8`
with tag `demo-vq-8`, exit 0, no force. `git ls-remote origin` at 14:54:23Z shows
`refs/tags/demo-vq-8` (tag object bf1a788 → ee41f6f) and `refs/heads/delivery/demo-vq-8`
at b7d804f; demo-vq-1..7, their branches and origin `main` (52da712) unchanged. Details in `remote-status.md`.

**R12 (2026-12-04T10:57Z):** main pushed as non-main branch `delivery/demo-vq-7`
with tag `demo-vq-7`, exit 0, no force. `git ls-remote origin` at 10:57:35Z shows
`refs/tags/demo-vq-7` (tag object 33c4786 → 77dbb2c) and `refs/heads/delivery/demo-vq-7`
at 726acaf; demo-vq-1..6 and origin `main` (52da712) unchanged. Details in `remote-status.md`.

**R11 (2026-12-04T08:00Z):** main pushed as non-main branch `delivery/demo-vq-6`
with tag `demo-vq-6`, exit 0, no force. `git ls-remote origin` at 08:00:15Z shows
`refs/tags/demo-vq-6` (tag object c9dead7 → c00234c) and `refs/heads/delivery/demo-vq-6`
at 6c52a76; demo-vq-1..5 and origin `main` (52da712) unchanged. Details in `remote-status.md`.

**R9 (2026-12-04T05:13Z):** main pushed as non-main branch `delivery/demo-vq-5`
with tag `demo-vq-5`, exit 0, no force. `git ls-remote origin` at 05:13:49Z shows
`refs/tags/demo-vq-5` (tag object 8f7040e → 16fd8c9) and `refs/heads/delivery/demo-vq-5`
at 4fb65aa; demo-vq-1..4 and origin `main` (52da712) unchanged. Details in `remote-status.md`.

**R7 (2026-12-04T03:12Z):** main pushed as non-main branch `delivery/demo-vq-4`
with tag `demo-vq-4`, exit 0, no force. `git ls-remote origin` at 03:12:59Z shows
`refs/tags/demo-vq-4` (→ 19ad5f6) and `refs/heads/delivery/demo-vq-4` at 9a20160;
demo-vq-1..3 and origin `main` (52da712) unchanged. Details in `remote-status.md`.

**R5 (2026-12-04T01:12Z):** main pushed as non-main branch `delivery/demo-vq-3`
with tag `demo-vq-3`, exit 0, no force. `git ls-remote origin` at 01:12:24Z shows
`refs/tags/demo-vq-3` (→ e1c13b9) and `refs/heads/delivery/demo-vq-3` at 50567ed;
demo-vq-1, demo-vq-2 and origin `main` (52da712) unchanged. Details in `remote-status.md`.

The R4 reviewer read `git ls-remote origin` again at 23:01:40Z and saw the same
refs. Local main from b52060c (the remote-status record) onwards is not on
origin. The tags and `delivery/demo-vq-2` are the reproducible checkout path
(`git fetch origin tag demo-vq-2`, then `git checkout demo-vq-2`).

**Optional owner step:** if origin `main` should match, a person runs
`git push origin main` from `/Users/puhonghan/Desktop/omni-ascii-engine` (a
fast-forward of the private repo's main; agents are blocked from it). This is
not a blocker for F8.

Re-rated BLOCKED → PASS after the R4 review (finding F8-1, `r4-review.md`).

## R4 review
Independent review: `r4-review.md` (chat-24). Changes applied:
- F7 close-up row and sequence caption (F7-1, F7-4)
- F6 plan-item note (F6-1) and F4 v1-only note
- F8 → PASS (F8-1)
- Python library resolution and `CARGO_TARGET_DIR` (F5-1)
- stale `#[ignore]` removed (F1-1)

The F2 gaps the review lists stay open (see `visual-gap.md` and `r4-review.md`).

## R14 — demo-vq-8 (ee41f6f)
Tag `demo-vq-8` → ee41f6f; demo-vq-1..7 unchanged, demo-vq-7 is the fallback.
On main after the N4 freeze and content9: replay 3c12bcc; core7 as 59bd0fc, 725280b,
14b2484, 8326e9f; content10 as fd47f6a + 61b1991 (`[[example]]`); light-cut gate
closed in ee41f6f. Evidence: `r14-evidence/README.md`.

| Item | R14 result |
|---|---|
| Light-cut gate | **CLOSED.** `CUT_FADE 0.25` WITHDRAWN and never implemented; all lights per hit (`MAX_LIGHTS_PER_HIT = MAX_LIGHTS = 32`). Tests in `crates/omni-core/tests/light_many.rs` include 9 and 12 equal lights (also 1, 8, 32; 12 near-equal; monotone when adding; ranking sweep; 16 lights with 4 moving). ADR 0007 and design.md amendments, `supervisor-light-cut-review.md` status |
| F1 checks | fmt OK, clippy OK, **280 passed, 0 failed, 1 ignored**, release OK, Python 41 OK, v1 courtyard PNG identical (`r14-evidence/checks-merged.txt`) |
| F4/F5/F6 Case B replay | content10's target script (reproduced byte for byte on merged main) replayed in Rust, C++ and Python on a frozen library: case-b-drive and case-b-drive-lamps-off **all 69 files identical** each (size, glyph, fg, bg, object, depth every 60 of 1200 steps, static lamp move, error cases, release/close) (`r14-evidence/replay/`) |
| F6 parity | all identical in 11 runs incl. case-b-static and case-b-drive; C++ 14470 checks, 0 failures (`r14-evidence/bindings-61b1991/run.txt`) |
| Case B frames | content10's `case-b/b2`–`b6` frames were rendered **before core7**. Rerendered on merged main in `case-b/r14-merged/`: B4 stats identical; lamps-off frames byte-identical; lamps-on frames differ in the beam pools (≤ 0.4 % of pixels); lamps on vs off now change 4636–5073 cells (2463 at the end) against 4471–4934 (2329) before. The mp4 was not rerendered |
| Case B status | B2/B3 by eye on stills and crops only; B4 numeric (unchanged); B6 continuity from content10's pre-core7 mp4, not rerendered. Camera input on the drive scene scripted only |
| Stop rule | read as: hold at trail ≤ 6.25 only while the leader is still, or below 4.6 at any time; go at > 6.75 (design.md amendment) |
| F2 | **FAIL** (no reference comparison of demo-vq-8). Against demo-vq-7 the named views are brighter (median luma hill-corner full 11.6 → 17.9, lantern-lane full 14.1 → 18.4) and the hill-corner figures read better; the lantern-lane roof is still a large field |
| F3 / F7 real input | **UNVERIFIED for this build**: no OS input check on `Omni hill-corner ee41f6f.app` or `Omni case-b-drive ee41f6f.app`. The supervisor's real-UI result counts for the 77dbb2c app only |
| Performance | NOT MEASURED |

**Apps for the supervisor's attach test (built 14:38–14:42 UTC at ee41f6f, `scripts/bundle-macos.sh`, `codesign --verify --deep` OK; real input UNVERIFIED for this build):**
- `/Users/puhonghan/Desktop/omni-ascii-engine/target/macos/Omni hill-corner ee41f6f.app`:
  `Contents/MacOS/omni-desktop` sha256 `dc084bf4458875b99bc397d0e011129ec130b94bdfbb1cb15b704c3a0e0df39d`,
  bundle id `dev.omni-ascii-engine.hill-corner.gee41f6f`.
- `/Users/puhonghan/Desktop/omni-ascii-engine/target/macos/Omni case-b-drive ee41f6f.app`:
  sha256 `39daf94c8ebf89c3f0d98abc47f933083a3b442adfd9520c148bd709af4bb159`,
  bundle id `dev.omni-ascii-engine.case-b-drive.gee41f6f`. The desktop has no pose-target
  driver: the cars stand at their start poses (`r14-evidence/out/desktop-case-b-drive-f120.png`).

## Tonight's stable build vs long-term F1–F8 (2026-12-04 evening)
Two records, kept apart (`.kiro/steering/release-validation.md`):
- **Tonight's stable build (candidate for demo-vq-9, not tagged until the release checks pass):** must be better than demo-vq-8,
  run, and be verified on one frozen source hash. Character fine detail is DEFERRED by the user's
  decision; this is not an F2 PASS. Status per item is in `r15-evidence/README.md` and is filled in at the freeze.
- **Long-term F1–F8:** unchanged. F2 stays **FAIL**; F3/F7 real input stay UNVERIFIED for every build the
  supervisor has not run.
- **content12 chosen by the user** ("就用新版", 20:5x UTC, after same-frame shots): 0d078d5 stays on main.
  Trade-off accepted as known: walker churn 27.4 % → 18.9 %, hands, knees, leg gap, hair, cheeks; but the largest
  same-glyph patch grew (hill-corner 17 → 21/22 cells, close-ups 66 → 105), roofs not done. Moving the
  close-up from f90 to f60 picks a moment without the lamp post in front; it does not fix occlusion over the run.
  Character detail moves to the next stage; long-term F2 stays FAIL.
- **core8 reverted (efa1ac3)** because frames became about 3.6x slower (89 s vs 25 s CPU for three frames
  of hill-corner) and so too slow for a real window. Its turn-flicker gain (Case B A-B-A 29.9 → 16.4 cells per
  step) is not in this build and is not counted. Branch `wt/vq-core8` (e7ecfe7) is kept for a later fix.
  Static-background A-B-A and beam-edge flicker (R14-7) are unresolved; no "no flicker" claim is made.

## Tonight's stable build: demo-vq-9 (source cd74c7f tree), 2026-12-04 21:07 UTC
Full per-item record, app paths, bundle ids, SHA256 and filming notes: `release-demo-vq-9.md`. Summary:
- PASS: fmt, clippy, 285 tests, release, Python 41 (once); three-language per-cell match on moving Case B with car lamps (69 files) and on hill-corner (21 files).
- Real window, lantern-lane app cd74c7f (supervisor): SEEN Left pans, minus zooms out, R restores the zoomed-in default view, the figure moves between screenshots, Escape quits; UNVERIFIED wheel, resize, continuous flicker-free; not a full PASS. Hill-corner app: UNVERIFIED.
- Case B mp4 comes from a script replay; supervisor ffprobe: 630 frames, 30 fps, 1440×1536, 21 s; it does not prove real-time 30 fps. No Kiro UI screen recording exists. Final code and assets equal cd74c7f (`git diff --stat cd74c7f..main -- crates assets bindings scripts` is empty).
- NOT DONE at the 21:10 stop: lantern-lane parity, the lamps-off replay, the Case A walk video. Case B mp4: 630 frames, 21.0 s (`r15-evidence/video/caseb-drive.mp4`), seen as stills only.
- Real window, Case B app cd74c7f (supervisor, about 20:58–20:59 UTC): live motion SEEN (cars change position and heading, beams move); Esc quit SEEN; flicker-free and the full replay loop NOT shown, not PASS; resize UNVERIFIED (a large black area was seen after a window-resize attempt; cause and whether the resize worked are not confirmed); R reset UNVERIFIED (R did not bring back the full scene). Both Case A apps: real input UNVERIFIED on cd74c7f.
- Loop timing of the drive in a real window is unmeasured.
- Long-term F1–F8 unchanged; F2 FAIL.

## R15 — content11 and desktop pose replay on main (not tagged yet)
`r15-evidence/README.md`. content11 (07e20cc) merged as f6cc67b, assets only: the coat glyph
fields are broken up (content's numbers: largest same-glyph figure patch 45/48/72 → 15/17/17 cells).
**Known regression:** walker frame-to-frame glyph churn 19 % → 27 %; the face is still flat; the lamp post
still crosses the walker in `character-f90`. Case A rerendered and two views opened; luma within ±3
of demo-vq-8. `omni-desktop --pose-script` (41baa32) replays the Case B drive in the desktop path
(headless frames equal the replay cells); window, OS input and live playback UNVERIFIED. F2 stays FAIL.

## N4 — Case B freeze and content9 on main (not tagged)
- Freeze (ADR 0007, design.md "Case B freeze (N4)"): 910e8a3, 585215e, bb3aa33,
  03cc2b3, dd542d8, 30557b3; evidence `case-b/freeze/README.md`. 271 passed,
  1 ignored; C++ 14470 checks; Python 40 OK; parity identical and byte-equal to
  demo-vq-7 in all ten runs. Case B B1–B6 stay NOT IMPLEMENTED / UNVERIFIED
  (motion scene, follow controller, replay and evidence are later items).
- content9 (5f46646) merged as 45a4d71 (assets only): roof/house 0.73
  (lantern-lane) and 0.74 (house-b), median luma 79.0 / 78.6, figures brighter
  than their ring, 12 lights in lantern-lane and hill-corner, lighter Case B
  tyres (content's numbers, `r13-content/`). Checks: fmt, clippy OK, 271
  passed, 1 ignored, release OK, Python OK, v1 courtyard PNG identical.
  Parity: `case-b/freeze/bindings-45a4d71/run.txt`.
- **Not yet checked:** motion pops at 12 lights. Lantern-lane and hill-corner now
  exceed 8 lights, so the strongest-8 cut binds; the R13 review measured up to 40
  popping cells per frame at 16 lights without the fade (R13-5). The fade is
  frozen in design.md and assigned to the core item; no motion evidence of the
  12-light scenes has been rendered or viewed.
- No new tag: the next demo tag waits for the freeze plus this merge plus the
  following items. F2 stays FAIL until a new comparison.
- **Tag gate (light cut):** the frozen `CUT_FADE 0.25` fade rule is WITHDRAWN
  (`supervisor-light-cut-review.md`: 9 or 12 equal lights would give zero
  direct light). **demo-vq-8 is not tagged** until core7's replacement rule
  lands with its regression tests (9/12 equal and near-equal lights, monotone
  irradiance when a light is added, pan continuity, the 12-light Case A
  scenes), or until this item is written here as FAIL.

## R12 — demo-vq-7 (77dbb2c)
Tag `demo-vq-7` (tag object 33c4786) → 77dbb2c; demo-vq-6 unchanged as the fallback.
Merged in series on main after the morning review (42f1eba), the coordination
docs (5e90c4e) and the bindings fix (fc78ebe): display2 as a3b1b3f, 242f833,
39eec66; content6 as fd8cc59; content8 as af5aead + cd76aa5 (its merge of
content6 not replayed); core6 as 0101a8c + 77dbb2c (form shading, depth-break
outlines, orientation marks in the object frame, 32 lights with the 8 strongest
per hit; no shipped scene has more than 8 lights, so neither the larger budget
nor the cut is exercised by any evidence frame, R13-8). Evidence:
`r12-evidence/README.md`. Reviews: `r12-review.md`, `r13-review.md`.

| Item | R12 result at 77dbb2c |
|---|---|
| F1 checks | fmt OK, clippy OK, **255 passed, 0 failed, 1 ignored**, release OK; v1 courtyard PNG byte-identical (`r12-evidence/checks-77dbb2c.txt`) |
| F4 C++ | `build.sh` 14460 checks, 0 failures in every parity run, on a frozen `@rpath` library copy (R12-3) |
| F5 Python | 35 tests OK on 3.9.6 and 3.12.8; the example runs end to end on 3.9 (R12-2, R12-7) |
| F6 parity | all identical on six default scenes, three `--light` runs and `case-b-static` (21 files each, spatial-test 15), frozen library sha256 f6222d32…a86c in the integrator's build dir (it identifies one build, not the commit: the R13 review's build of the same commit is 5d6ca0ec…3ac5 with identical frames, R13-9) (`r12-evidence/bindings-77dbb2c/run.txt`) |
| F2 | **FAIL** for demo-vq-6 (supervisor) and for demo-vq-7 (R13 review). At 77dbb2c roofs are smaller than before but still larger than the walls in lantern-lane (1.26) and hill-corner house-b (1.48); shaped coats; broken-up side wall; frames much darker (median luma −15.4 / −19.8, R13-3) |
| F3 / F7 real input | UNVERIFIED. Integrated `.app` ready for the supervisor's attach test (below) |
| Core6 note | its own probe: walker (entity 60) red-coat glyph change per frame rose 4.6 % → 5.3 %, after the whole-cell shift 6.7 % → 7.4 % (`probes/r12/README.md`) |
| Performance | NOT MEASURED |

**Integrated `.app` for the supervisor's attach test (built 10:26 UTC at 77dbb2c):**
- path: `/Users/puhonghan/Desktop/omni-ascii-engine/target/macos/Omni hill-corner 77dbb2c.app`
- executable `Contents/MacOS/omni-desktop` sha256 `e9edfbe1cf0d2817db238200ce44d90f65635d7e4533d4d2f6615276f731bb17` (after ad-hoc signing; `codesign --verify --deep` OK)
- bundle id `dev.omni-ascii-engine.hill-corner.g77dbb2c`; default scene hill-corner
- main commit `77dbb2c95a48aaf45e75bb532297196b8d7e67ec`

## R11 — demo-vq-6 (c00234c)
Merged in series on main after the R10 fixes (eb2978a review, 9686cf1
`--light <index|id>` for the parity scripts and lamp-off test asserts, 3b40ec2
report fixes): content5 `45148df` as `c00234c` (assets only: hill-corner
house-b turned 45°, zoom 15.7, figures 258/246 cells; the staff at the side
hand; lantern-lane pines, trees, larger dormers and props in the dark areas;
warm lantern-flame material; ambient and moon slightly raised). Media index:
`r11-evidence/README.md`.

| Item | R11 result at c00234c |
|---|---|
| F1 checks | `cargo fmt` OK, `clippy -D warnings` OK, `cargo test` **249 passed, 0 failed, 1 ignored**, release build OK; v1 courtyard PNG byte-identical (`r11-evidence/bindings-c00234c/checks.txt`) |
| F4 C++ | `bindings/cpp/build.sh` exit 0, 14460 checks, 0 failures in all nine parity runs (`r11-evidence/bindings-c00234c/run.txt`) |
| F5 Python | 34 tests OK (`checks.txt`) |
| F6 parity | all files identical on six default scenes and three `--light` runs (lantern-lane and -lamp-blocked `lamp-door`, hill-corner `lamp-square`); hill-corner `ids [36]`; set_input alone 503 cells; Python `moved.txt` = `omni-cli --move` render |
| F7 continuous | every frame 241–541 a camera step; residue after undoing the shift pan x median 31, pan y median 25.5; all six consecutive tiles opened (decoded frames viewed; mp4 playback left to the supervisor); red coat 4.4 % raw / 4.3 % after shift (walker entity 60) |
| F7 close-ups | both full stills and all nine named views opened; `lamp-off`, `lamp-blocked` not opened |
| Tag | `demo-vq-6` → c00234c: clearly better than demo-vq-5 (larger figures, staff beside the coat, dark areas filled, warm lantern flames, lower pan residue) |
| F2 | UNVERIFIED: integrator notes in `visual-gap.md` "R11"; open: no warm rim on figures, lamplighter chest block grey in its view, roof the largest plane |
| Performance | NOT MEASURED |

Status labels F1–F8 are unchanged by R11: F1, F4, F5, F6, F8 PASS; F2, F3, F7
UNVERIFIED (real keyboard/mouse on the new layouts and supervisor viewing open).

## R9 — demo-vq-5 (16fd8c9)
Merged in series on main: content4 `c93f274` as `ec95aab` (smaller brims with
lit head and face, hill-corner houses apart, lantern-lane dormers and chimney
glow, arch rings and keystones, door and west lamp pools with worn patches),
then core5 as `74a202f` + `16fd8c9` (one snap shift moves body, shadow and body
light together; view-facing normal on thin bars; 2 new tests). The lamp-off
test now also expects `lamp-door-pool` off and still requires every other
light unchanged, so it is not weaker. Media index: `r9-evidence/README.md`.

| Item | R9 result at 16fd8c9 |
|---|---|
| F1 checks | `cargo fmt` OK, `clippy -D warnings` OK, `cargo test` **249 passed, 0 failed, 1 ignored**, release build OK; v1 courtyard PNG byte-identical |
| F4 C++ | `bindings/cpp/build.sh` exit 0, 14460 checks, 0 failures, C11 smoke OK (`r9-evidence/bindings-16fd8c9/run.txt`) |
| F5 Python | 33 tests OK (same `run.txt`) |
| F6 parity | all 21 files identical on hill-corner, lantern-lane, -lamp-off, -lamp-blocked, v2-uses fixture lantern; spatial-test 15/15. hill-corner `ids [36]`; set_input alone changes 332 cells; Python `moved.txt` = `omni-cli --move` render byte for byte |
| F7 continuous | every frame 241–541 a camera step; residue after undoing the shift pan x median 35, pan y median 36; all six consecutive tiles opened (decoded frames viewed; mp4 playback left to the supervisor); walker body, shadow and light move together (R8-1) |
| F7 close-ups | both full stills and all nine named views opened; `lamp-off`, `lamp-blocked` not opened |
| Tag | `demo-vq-5` → 16fd8c9: clearly better than demo-vq-4 (houses apart, lit faces under smaller brims, dormers and chimney glow, residue equal or lower) |
| F2 | UNVERIFIED: integrator notes in `visual-gap.md` "R9"; no reference comparison by the supervisor |
| Performance | NOT MEASURED |

Status labels F1–F8 are unchanged by R9: F1, F4, F5, F6, F8 PASS; F2, F3, F7
UNVERIFIED (real keyboard/mouse on the new layouts and supervisor viewing open).

## R7 — demo-vq-4 (19ad5f6)
Merged in series on main: content3 `e2489f1` (hat rims and fill, slate roof
with eave and dormer, arched surrounds, path curbs, ground patches, 20×20
ground, ambient 0.24), then core4 `83789f0` + `19ad5f6` (thin-part width at
most one cell per zoom step, whole-cell figure steps, compact lantern, exact
vertical pan, 4 new tests). Media index: `r7-evidence/README.md`.

| Item | R7 result at 19ad5f6 |
|---|---|
| F1 checks | `cargo fmt` OK, `clippy -D warnings` OK, `cargo test` **247 passed, 0 failed, 1 ignored**, release build OK; v1 courtyard PNG byte-identical; golden dir unchanged |
| F4 C++ | `bindings/cpp/build.sh` exit 0, 14460 checks, 0 failures, C11 smoke OK (`r7-evidence/bindings-19ad5f6/run.txt`) |
| F5 Python | 33 tests OK (same `run.txt`) |
| F6 parity | all 21 files identical on hill-corner, lantern-lane, -lamp-off, -lamp-blocked, v2-uses fixture lantern; spatial-test 15/15. hill-corner controlled `ids [36]`; set_input alone changes 518 cells; Python `moved.txt` = `omni-cli --move` render byte for byte |
| F7 continuous | every frame 241–541 a camera step; pan-y residue after undoing the shift median 36 cells (R6: 152), same as pan x; opened pan-y 310–315 and zoom-in 400–405 tiles (decoded frames viewed; mp4 playback left to the supervisor) |
| F7 close-ups | opened full lantern-lane, `house`, `character`, `lamplighter`, `square`; not opened listed in the README |
| F2 | UNVERIFIED: integrator notes in `visual-gap.md` "R7"; no reference comparison by the supervisor |
| Performance | NOT MEASURED |

Status labels F1–F8 are unchanged by R7: F1, F4, F5, F6, F8 PASS; F2, F3, F7
UNVERIFIED (real keyboard/mouse on the new layouts and supervisor viewing open).

## R10 review
Independent review: `r10-review.md` (chat-27, at demo-vq-5). No High findings;
verdicts match this file. Changes applied:
- F7 coat and thin-part numbers on 16fd8c9 with ids 45 (walker) and 25 (door
  lamp): red coat 6.2 % raw, 5.8 % after shift; core5's probe was on 510b49e (R10-4)
- F6 says the default lamp stage switches light 0 (`moon`); `--light
  <index|id>` added to the Rust parity test, C++ example, Python example and
  both parity scripts; parity rerun with `lamp-door` (R10-5, 9686cf1)
- lamp-off sample test: pool lookup unwrapped, pool on in the base scene,
  equal light counts (R10-6, 9686cf1)
- "thin post crossing the walker" corrected to the walker's own staff (R10-2)
- R10-1, R10-2, R10-3, R10-7 recorded as open F2 gaps in `visual-gap.md`

## R8 review
Independent review: `r8-review.md` (chat-26, at demo-vq-4). No High findings;
verdicts match this file. Changes applied:
- F1–F7 cite 19ad5f6 and `r7-evidence/`; header no longer says R5/R7 changed
  assets and sampling only; 247 passed, 1 ignored (R8-4)
- F6 `ids [36]`, set_input alone 518 cells (R8-4)
- F7 thin-width and coat numbers on 19ad5f6 with entity ids 23 and 43 (R8-5)
- F7 and `visual-gap.md`: whole-cell walker steps as a known motion trait for
  the supervisor to judge in playback (R8-1)

Open for core5/content4: R8-2 hats/heads, R8-3 roofs and hill-corner houses,
R8-6 faint pools, R8-7 one post edge flips on pan y.

## R6 review
Independent review: `r6-review.md` (chat-25, at demo-vq-3). Verdicts match this
file. Changes applied:
- F1 test count 243 passed, 1 ignored (R6-5)
- F4 and F5 cite the e1c13b9 run (R6-5)
- F6 set_input alone 486 cells; 1875 is start → moved (R6-5)
- r5 README: `lamp-on.png` byte-identical to `full-lantern-lane.png` (R6-5)
- F7 "decoded frames viewed", mp4 playback left to the supervisor (R6-6)

Open for core4/content3: R6-1 thin-part widening, R6-2 coat churn, R6-3 vertical
pan sparkle, R6-4 dark hats (F2).

## Limits and follow-up
- **F2:** needs the supervisor's new-build comparison. The visible gaps are
  listed in `visual-gap.md`.
- **Real input:** observed only on the hill-corner 77dbb2c app (supervisor,
  midday). Lantern-lane, Case B and the demo-vq-8 ee41f6f apps (hill-corner,
  case-b-drive) are UNVERIFIED. The supervisor checks them through the UI.
- **Platforms:** only macOS arm64 was run. Windows, Linux and low-spec
  machines are not verified.
- **Not done:** free rotation, an editor, mesh import and a full game are out
  of scope.
