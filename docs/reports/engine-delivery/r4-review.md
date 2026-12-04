# R4 independent review — engine-delivery acceptance at demo-vq-2 (65a8108)

Reviewer: kirocrew-worker chat-24 (claude-opus-5.5), read-only. I wrote none of this work.
Time: 2026-12-03 22:45–23:10 UTC (`date -u`). Platform: macOS arm64 (same machine as the integrator), rustc 1.95.0.
Checkout: `git worktree add --detach .local/review/wt-r4 demo-vq-2` → 65a8108.
Target dir: `CARGO_TARGET_DIR=.local/review/r4-target`. No benchmark, profiling, frame-rate or RSS sampling was run.
Report under review: `docs/reports/engine-delivery/acceptance.md` as of main b52060c (b4c9b79 + remote update).
Reference: I did not view the reel. Reference statements below come only from the supervisor's notes in `visual-gap.md`.

## What I reproduced

| Check | Result | Evidence |
|---|---|---|
| `cargo fmt --all -- --check` | exit 0 | `.local/review/r4-cargo.log` |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | same |
| `cargo test --workspace` | 236 passed, 0 failed, 2 ignored | same |
| `cargo build --workspace --release` | exit 0 | same |
| `bindings/cpp/build.sh` | exit 0, "14460 checks, 0 failures", C11 smoke OK | `.local/review/r4-cpp-build.log` |
| Python unittest (with `OMNI_FFI_LIB` = my lib) | 33 run, OK (skipped=1); OK with 0 skips once `target/` pointed at my build | see F5-2 |
| `pip install -e bindings/python` in a fresh venv, then load lantern-lane, step, render, close, use-after-close, bad path | size (240, 68); `EngineClosedError`; `OmniIOError OMNI_E_IO` | `.local/review/r4-venv` |
| `parity3.sh` lantern-lane / hill-corner / spatial-test, 60 steps | all 21 / 21 / 15 files identical | `.local/review/r4-parity-*/parity3-result.txt` |
| My lantern-lane sha256 vs R3 `bindings-65a8108/parity3-lantern-lane.txt` | every hash the same | diff of hash columns, no output |
| 720-frame lantern-lane sequence, same script as R3 | 720 PNG + 720 `.txt` frames | `.local/review/r4-seq/` |
| Extra sequence: 30 × (`pan 1,0; wait 1`), then 30 × (`zoom 1.02; wait 1`) | 80 frames | `.local/review/r4-seq-pan/` |
| `omni-cli render --format json --steps 100..160` (per-cell object ids) | 61 frames | `.local/review/r4-json/` |

Images I opened and looked at: `r3-evidence/out/full-lantern-lane.png`, `full-hill-corner.png`, `lamp-off.png`, `close-character-f1.png`, `close-house.png`, `close-lamp-door.png`. I also opened tiles I made: mp4 frames 200–203 (`r4-frames/mp4-200-203.png`), my dump frames 101–106 cropped on the walker (`r4-frames/seq-101-106-walker.png`), zoom frames 41–46 cropped on the house (`r4-frames/zoom-41-46-house.png`) and close mp4 frames 60–65 (`r4-frames/mp4-close-60-65.png`). Tiles were cropped and scaled ×2 nearest-neighbour; nothing else was changed.

## Findings

Severity: **High** = a claim or status is wrong or the evidence does not show what it says. **Medium** = a real gap the report should state. **Low** = wording or reproducibility.

### F7-1 — High — the 12 s "continuous" sequence holds no continuous camera motion
- `ScriptRunner::next_frame` (`crates/omni-desktop/src/input.rs` ~l.265) runs every command up to the next `wait` or `dump` in one frame. The R3 script has no `wait` between the 120 pan/zoom commands.
- So all 40 + 20 pans and 30 + 30 zooms land in **frame 421**, and `reset` lands in **frame 481**. In my rerun these are the only frames where more than 1000 cells change (12552 and 12565 of 16320). Every other frame changes only 41–110 cells, all near the walker.
- `r3-evidence/README.md` says "then pan, zoom in/out, reset" and `acceptance.md` F7 counts it as continuous camera evidence. The file actually shows 7 s of a static camera, then two jump cuts. Pan and zoom stability has not been shown in motion.
- Command: `python3 /tmp/r4_big.py .local/review/r4-seq` (prints `421 12552`, `481 12565`).
- Fix: put `wait 1` after each camera command (as in my `r4-seq-pan`), re-render, re-encode and re-view. Correct the README wording now.

### F7-2 — Medium — thin features pop during zoom
- In `r4-seq-pan`, each `zoom 1.02` frame changes about 3450–3660 glyphs (21%).
- In `zoom-41-46-house.png`, the lamp cage changes from two `@@@ @@@` panels to one merged `@@@@@@@@` block and back between neighbouring frames. Arched-window `@` masses change outline frame to frame.
- One sample per cell aliases thin bars at sub-cell scale. Note that 1.02 per frame is a fast zoom (~3.3× per second).
- Fix: list zoom popping in the F7/F2 gaps. Consider a small fixed coverage supersample for thin parts (tech.md allows this), or a slower zoom step for the demo.

### F7-3 — Medium (positive with a caveat) — a static camera is stable, the walker's coat "boils"
- Static camera, frames 101–160, using object ids from `omni-cli` JSON:
  - Every static-object cell change is within 21 cells of the walker's box. Most are within 5 cells; they are its shadow on ground, path and the door lamp.
  - No static surface churns anywhere else in the frame.
- Pan is texture-stable: each `pan 1,0` frame equals the previous frame shifted one column, except 84–104 cells (the walker).
- The walker covers about 247 cells. On average 65 of them (27%) change glyph each frame while the object stays the same (`/tmp/r4_cls.py`). In `seq-101-106-walker.png` and `mp4-close-60-65.png` the red coat's `x%#+` pattern visibly reshuffles every frame. Hat and staff stay steady.
- Character materials are `anchor: object` (`assets/models/materials.json`). The churn is therefore sub-cell motion (~0.4 cell per frame at zoom 20) plus limb pose, not a screen-space bug.
- Fix: report it as an open continuous-motion gap. Options: a lower-frequency coat pattern, or snapping coat texture to limb-local coordinates.

### F7-4 — High — "Visual: full view, assets, character close-ups — PASS (viewed)" overstates
- `r3-evidence/README.md` itself marks `close-terrace-crates.png`, `close-lamp-door.png` and `close-hill-houses.png` as "no (generated, not opened)".
- I opened `close-lamp-door.png`. It does **not** show "its light on path/wall": the ground round the post is the same dark olive `;` field, the door is not in view, and the walker is cut off at the bottom edge.
- `close-house.png` is about 70% empty roof plane (`=~` rows). The arched windows sit cut off along the bottom edge. A floating `@` crescent with no visible support sits upper-left.
- Fix: change the row to UNVERIFIED, or to "captured; partly viewed", and keep the quality judgement under F2. Reframe `close-house` and `close-lamp-door`, or caption them for what they show.

### F6-1 — Medium — on the v2 scenes, "moved" is not controlled movement
- Lantern-lane and hill-corner have no controllable entity: `effects-*.txt` shows `ids []`. On those scenes `move [1,0,0]` does nothing.
- The "start → moved: 1755" change is the waypoint walker walking during 60 steps.
- `binding-review-plan.md` item 1 asks for a v2 scene "including … controlled character". Acceptance does say `set_input` is shown only on spatial-test (v1).
- Parity itself is real: I reproduced identical size, text and raw cells in all three languages, with the same hashes as R3.
- Fix: rename the stage, or add a controlled entity to a v2 fixture and include it in the parity run. Otherwise state in F6 that plan item 1 is met only on v1.

### F5-1 — Low — skipped test, and parity can load a different library than intended
- `bindings/python/omni_ascii/_native.py` `default_library_candidates()` walks *parent* directories for `target/release/libomni_ffi.dylib`. It ignores `CARGO_TARGET_DIR`.
- From my worktree under `.local/review/`, it resolved to the **main checkout's** `/Users/puhonghan/Desktop/omni-ascii-engine/target/release/libomni_ffi.dylib`, not the build under test.
- `parity3.sh` builds C++ against `$CARGO_TARGET_DIR` but does not set `OMNI_FFI_LIB` for Python. So a "three-language" run can compare Python on another build.
- With `OMNI_FFI_LIB` set, results were identical, so the current claim holds.
- `test_parity.RustCliParityTests.test_full_frame_matches_rust` silently skips unless `<repo>/target/release/omni-cli` exists. It passed once I linked `target` to my build.
- Fix: have `parity3.sh` export `OMNI_FFI_LIB="$target/release/<lib>"`. Have the Python tests honour `CARGO_TARGET_DIR`.

### F1-1 — Low — stale `#[ignore]`
- `crates/omni-desktop/tests/desktop_args.rs:121` is ignored because "omni-scene visual.rs is todo!() until wt/vq-content lands". That work has landed and no `todo!()` remains in `crates/`.
- `cargo test -p omni-desktop --test desktop_args -- --ignored` passes (1 passed).
- Fix: remove the ignore. Otherwise the 236 count leaves out a passing v2 headless test.

### F1 — confirmed PASS
- `render.rs` casts one ray per cell. `shade_visual_cells` re-hits only the winning entity per cell, and `shade_hit` → `irradiance_with` → material `shade` writes glyph, fg and bg straight into `CharacterFrame` cells.
- I found no image buffer or 3D colour framebuffer. `light.rs` states there is no screen-space glow pass. There is no bloom, blur or post-process code in `crates/*/src`.
- Grepping `crates/*/src` for scene names (lantern, hill-corner, courtyard, spatial-test, bench-1000) finds only a doc-comment example of a part name (`"lantern"` in `schema.rs:172`). No branch uses a scene name.

### F3 — UNVERIFIED is correct
- Both v2 layouts use the same five `assets/models/*.json` libraries, with 36 and 25 entities.
- Real keyboard input is quoted from the supervisor on courtyard / display build 8a9f497, not on demo-vq-2 or the new layouts. Keep it UNVERIFIED.

### F4 — confirmed PASS
- Build and tests reproduced (see the table above).
- `test_omni.cpp` checks ABI version, `sizeof(OmniCell)` = 16 and every field offset, NaN/Inf inputs, and move/destroy.
- Limit: `build.sh` runs `test_omni` and `c_smoke` only on `spatial-test.json` (v1). The v2 C++ path runs only through `parity.sh`. Worth one line in F4.

### F5 — confirmed PASS
- Real venv `pip install -e`, import, the context manager, close then `EngineClosedError`, and a mapped I/O error all worked. Subject to F5-1.

### F8-1 — High — status label is stale
- `git ls-remote origin` at 23:01:40 UTC showed:
  - `refs/tags/demo-vq-1^{}` → 3c98384
  - `refs/tags/demo-vq-2^{}` → 65a8108
  - `refs/heads/delivery/demo-vq-2` → b4c9b79
  - `refs/heads/main` → 52da712
- The stable tag and a reproducible checkout path are on the private remote. b52060c updated the text but kept the label BLOCKED "pending review".
- `demo-index.md` still says "Not pushed" for both tags.
- Recommendation:
  - Re-rate F8 to PASS: the tag is on the remote, and acceptance.md, visual-gap.md, the execution log and the media index exist.
  - Record origin `main` at 52da712 as a person's optional fast-forward, not a blocker.
  - Fix the "Not pushed" lines in `demo-index.md`.

### F2 — stays UNVERIFIED. Gaps I saw versus the supervisor's reference notes

| Dimension (visual-gap.md reference note) | What I saw in demo-vq-2 output | Gap |
|---|---|---|
| Silhouette/detail: steep roof, repeated arched warm openings, thin rails/posts, vegetation readable at scene scale | `full-lantern-lane.png`: steep `~=^` roof and `@` arches read. The house is cut off by the left frame edge. Rails and fences are a few `!`/`\|` cells. | Thin details are near invisible at default zoom; the main building is cropped. |
| Character: hat rim, clothing contour, limbs, held object, changing poses | `close-character-f1.png` (zoom 60): dark hat disc, red coat block and staff line. No readable face, hands or separate legs. At default zoom the walker is a ~6×12 red block with a dark cap. | Anatomy is not readable; at scene scale the figure reads as a red rectangle. |
| Surface glyph material: varied dense marks give form | Roof is mostly uniform `=`/`~` rows (`close-house.png`). `@` is reused for windows, lamp glass, foliage clumps and tree fruit, so the glyph does not separate materials. | Few glyph families; `@` is overloaded; large roof and ground areas are flat. |
| Light/occlusion: warm openings on cold dark scene, bright form separation on character | Lamp on vs off (`lamp-off.png`) clearly lights wall, roof underside and the path pool. Windows glow. The character shows no warm rim at the default or lamp close-up camera. `close-lamp-door.png` shows no visible pool round its post. | No character rim or form light; some lamps show no visible spill. |
| Composition: layered building/terrace/rail/vegetation, then a close-up | Right ~40% of `full-lantern-lane.png` and the middle of `full-hill-corner.png` are low-information dark ground. Hill-corner has a hard black wedge under the central lamp (rows ~1220–1450 px), which reads as an artifact. Roof planes blend into the dark ground. | Large empty areas; building cropped; roof/ground contrast weak; the black wedge needs checking. |
| Continuous stability | See F7-1 to F7-3: a static camera is stable; the coat boils; zoom pops thin parts; pan/zoom were never captured as motion. | Continuous camera evidence is missing; character texture shimmers. |

## Status changes I recommend

| ID | Report | Recommended | Why |
|---|---|---|---|
| F1 | PASS | PASS | reproduced; un-ignore F1-1 |
| F2 | UNVERIFIED | UNVERIFIED | no reference comparison of this build; gaps above |
| F3 | UNVERIFIED | UNVERIFIED | real input on new layouts not done |
| F4 | PASS | PASS | reproduced; note v1-only `test_omni` |
| F5 | PASS | PASS | reproduced; fix F5-1 library resolution |
| F6 | PASS | PASS, with plan item 1 stated as v1-only | F6-1 |
| F7 | UNVERIFIED | UNVERIFIED, with the close-up row downgraded and the sequence caption corrected | F7-1, F7-4 |
| F8 | BLOCKED | PASS (origin main fast-forward optional) | F8-1, ls-remote 23:01:40Z |

Not checked: the reference reel itself; real keyboard/mouse input; `close-terrace-crates.png`, `close-hill-houses.png`, `lamp-blocked.png` (not opened); other OS/CPU; a fresh clone from the remote. Performance NOT MEASURED, by user decision.
