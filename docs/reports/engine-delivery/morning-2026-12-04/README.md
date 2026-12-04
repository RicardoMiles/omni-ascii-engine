# 2026-12-04 08:00 London — independent morning review

Reviewer: Codex supervisor. This is the user's one-off morning check, not a restart of Codex's continuous goal. Kiro remains responsible for its existing execution loop. No benchmark, profiling, FPS, RSS or cost measurement was performed.

## Build and overnight progress

- Rendered evidence judged: `demo-vq-6` → `c00234cfb772bc277248053c54ea89dfe6324f5c`, R11. Local HEAD at inspection began `6c52a76`, then `ca23d68` (remote-status documentation). `git diff c00234c -- crates assets bindings scripts` was empty at inspection.
- Direct `git ls-remote origin` confirmed `delivery/demo-vq-6` at `6c52a76`, tag `demo-vq-6` peeled to `c00234c`. Remote main was still `52da712`; opening the default branch does not show the latest demo.
- Kiro's actual Board showed 27/28 milestones done and one integrator task running; model claude-opus-5.5, Trust, goal cycle 41. The goal control displayed the next cycle in approximately 10 hours 28 minutes. This is a UI observation, not proof of a deliberate pause or a guarantee that workers need a nudge.
- Stable tags demo-vq-1 through demo-vq-6 exist. New geometry, materials, lights, two v2 layouts, original model libraries, C ABI/C++ wrapper and Python package are real code, not only documentation.

## Independent engineering checks

- `cargo test --workspace --locked`: 249 passed, 0 failed, 1 ignored (timing bench not executed). See `rust-tests.log`.
- `cargo fmt --all -- --check`, clippy workspace/all-targets with warnings denied, and workspace release build: exit 0. See corresponding logs.
- C++ build/test: 14,460 checks, 0 failures; C11 smoke test passed. The real lantern-lane scenario with `--light lamp-door` produced identical Rust/C++ frame text, dimensions and raw cell records. See `cpp-build.log` and `rust-cpp-parity.log`.
- Default `python3` here is 3.9.6. All 34 Python unit tests passed, but the real example failed at `bindings/python/examples/run_scene.py:97`: `Path.write_text(..., newline="")` raises `TypeError`. `pyproject.toml` declares Python >=3.9. This is a reproducible compatibility/delivery defect not covered by the unit suite. See `python39-example-failure.log`.
- **Python 3.12 serial rerun passed:** `PYTHONPATH=bindings/python bindings/python/parity3.sh --light lamp-door assets/scenes/lantern-lane.json /tmp/omni-morning-parity-py312-serial 60 /opt/homebrew/bin/python3.12` exited 0. All 21 files were identical in Rust, C++ and Python, including dimensions, text and per-cell glyph/fg/bg/object/depth. See `python312-parity3-result.txt`, `python312-run.json` and associated logs. The 3.9 example defect remains.
- An initial 3.12 attempt overlapped a workspace release rebuild and aborted in C++ with dyld unable to find `target/release/deps/libomni_ffi.dylib`; the serial rerun succeeded. This is a transient overlapping-build failure, not an established core renderer defect. Keep validation on a stable build/library rather than a concurrently rewritten target directory.

## Actual visual comparison

Reference reopened in the in-app browser: https://www.instagram.com/reel/Df_JH2FhK_G/ . Dismissed the sign-up overlay; actual video screenshots showed the wide-brim character with curved hat, detailed clothing and limb silhouette, and the architecture with repeated arched lit windows and fine rails. No claim about the reference's internal pipeline or performance.

Actual R11 images opened: `../r11-evidence/out/full-lantern-lane.png`, `full-hill-corner.png`, and `views-lantern-lane/character-f90.png`. These are engine outputs, not generated concept art.

**F2: NOT PASSED on the images reviewed.** This now has an independent visual comparison; it should not remain merely "waiting for supervisor comparison". The improvement over the old courtyard is substantial, but comparability to the reference is not established and visible gaps remain:

| Dimension | Observed gap | Suggested next implementation focus |
|---|---|---|
| Character silhouette | Recognizable hat, coat, lantern, staff and legs; torso and limbs still read as assembled blocks. The reference has clearer curved volumes and finer outline detail. | Refine reusable character parts: tapered torso/coat hem, rounded brim, shoulder/hand/boot shapes and separation. Preserve world-space geometry and the same asset schema. |
| Material and form | Large fields of repeated `X`, `A/v` and stripe-like glyphs flatten coat and roof surfaces. The reference has finer local detail and changes that communicate shape. | Tune bounded per-cell coverage/orientation and object-space material scale; author folds, trim and variation deliberately. Increasing density or adding random glyphs alone does not resolve form. |
| Architecture/composition | Roofs dominate both layouts; the central house/figure/ground hierarchy is weaker and some adjacent wall/roof masses visually merge. | Reduce roof dominance through asset proportions/camera composition; separate eaves, arches, openings and rails. Use the second layout to check the same changes generalize. |
| Lighting | Warm windows and ground pools are visible. Figures have comparatively flat colour blocks and weak edge separation. | Improve directional form shading and local figure/background separation with existing lighting/material controls. An eight-light cap is a design constraint to address, not a visual acceptance exemption. |
| Animation | Walking poses differ in images and the movie; the whole-cell stepping strategy is documented. | Judge close-view gait, foot contact, arm/lantern motion and stepping in playback before accepting natural motion. Do not infer smoothness from stills or successful encoding. |

## Motion and real input evidence

- Opened `../r11-evidence/out/dense-lantern-lane.mp4` in QuickTime, started playback, observed the player advance from 0 to its 12-second endpoint, then replayed from 4 seconds and captured the translated composition. The character position/pose changes and camera translation are visible.
- The tool provides screenshots at sampled instants, not human-equivalent uninterrupted perception of every frame. This proves playable continuous media and observed motion, **not a blanket no-flicker/no-judder pass**. The close character movie and every transition have not been exhaustively reviewed.
- Built a fresh bundle using `scripts/bundle-macos.sh assets/scenes/hill-corner.json`. Build succeeds and resources include the v2 scene and models. The previous main target had no `.app` before this check.
- Native automation initially resolved the old courtyard worktree bundle because both apps use the same bundle id. Closed the old instance with Escape. Direct attachment to the new main bundle still timed out.
- Copied the newly built bundle to ignored `.local/Morning Review.app`, changed only its app identity/name and ad-hoc signature to isolate registration, and retried. Attachment again timed out while its process existed. The cause remains undiagnosed. Both test processes started by this review were terminated afterwards.
- Therefore **new-layout keyboard, wheel, resize, controlled movement and Escape remain UNVERIFIED / automation-blocked**. Do not convert the old courtyard keyboard observations into new-scene PASS. Build success and prerecorded/headless output do not prove the live window experience.
- Exact desktop executable hashes are in `build-identity.txt`. The review bundle was copied from the newly built bundle without source changes, then re-signed. The executable hashes differ after signing; this is not a byte-identical artifact claim.

## Suggested order before the competition deadline

1. Keep `demo-vq-6` immutable as a fallback. Make the live native launch/input path reliably reviewable, and fix the Python 3.9 example mismatch (or explicitly raise/document the minimum version and test the real example).
2. Focus the next visual slice on character form, material scale and light separation; avoid another round consisting only of extra props or more test reports.
3. Re-render the same full/close views and fixed movement/camera script for comparison, and run the same Rust/C++/Python cell-parity scenario on a frozen library build.
4. Prepare a direct runnable demo and short recording with clear revision/platform instructions. F1–F8 is not yet all passed; no automatic competition submission or public-repository change.

The repository's older top-level task checkboxes/Go Mode text lag the later evidence and the user's stop-supervision instruction. Kiro should reconcile status when recording this review; Codex does not restart continuous supervision here.

## Final morning status

Kiro was rechecked at approximately 08:10: R12 independent review already running, 28/29 board items done, cycle 42. The morning findings and report location were delivered to the existing conductor; no duplicate worker or Codex continuous goal was created. The main worktree report is left for the integrator to commit under its existing ownership. The one-off Codex morning automation is removed after this report; Kiro's own work is not stopped.
