# Case B freeze (N4) — evidence

Integrator chat-17 (claude-opus-5.5), 2026-12-04 11:00–12:45 UTC (`date -u`). Base main 4fe3604.
Contract: `docs/adr/0007-case-b-pose-yaw-mounted-spot-lights.md`; design: `.kiro/specs/engine-delivery/design.md`
"Case B freeze (N4)" (frozen API, light-cut fade rule, follow-controller numbers, ownership).
Platform: macOS arm64, rustc 1.95.0, CPython 3.9.6 and 3.12.8. Performance NOT MEASURED.

## Commits
| Commit | What |
|---|---|
| 910e8a3 | core: `Motion::Driven`, `EntityPose`, `Simulation::set_pose_target` / `entity_pose`, `World::heading`, turned collision box with refused turns, `LightMount`, `Spot`, `CoreError::NotDriven`; `tests/case_b_freeze.rs` (10 tests) |
| 585215e | scene: schema v3 (`driven`, `lights[].mount`, `lights[].spot`), `SceneError::NeedsV3`; `tests/scene_v3.rs` |
| bb3aa33 | ffi: ABI v1 revision 1 (`omni_abi_revision`, `OmniPose`, `omni_engine_set_pose_target`, `omni_engine_entity_pose`); C++ and Python wrappers; tests |
| 03cc2b3 | test: a run-time turn renders byte-identical to the same load-time yaw |
| dd542d8 | ffi: revision-1 `omni_engine_light_set_pos` (unmounted lights), C++ `set_light_pos`, Python `light_set_pos` (R13-6) |
| 30557b3 | design section, ADR 0007, tasks.md N4 |

## Results
| Check | Result | File |
|---|---|---|
| fmt, clippy `-D warnings`, `cargo test --workspace --locked`, release build at dd542d8 | OK; **271 passed**, 0 failed, 1 ignored (255 before + 16 new) | `checks-dd542d8.txt` |
| Python suite (3.9.6 and the checks run on 3.12) | 40 tests OK (incl. `test_pose.py`) | `checks-dd542d8.txt` |
| `bindings/cpp/build.sh` | exit 0, **14470 checks**, 0 failures (14460 + revision-1 checks), C11 smoke OK | `bindings-dd542d8/run.txt` |
| v1 courtyard `--dump-png` | byte-identical to the pre-round-2 smoke PNG (`cmp`) | — |
| round-1 goldens (`crates/omni-scene/tests/golden/`) | unchanged, tests pass | — |
| three-language parity, frozen library, own target dir (`CARGO_TARGET_DIR=.local/integ/n4-target`), 12:14:43–12:43:18Z | all ten runs identical (21 files each, spatial-test 15), incl. `case-b-static` | `bindings-dd542d8/` |
| parity sha256 lines vs demo-vq-7 (`r12-evidence/bindings-77dbb2c/`) | identical in all ten runs: the freeze changes no existing frame | sorted compare |

What the new tests show (`crates/omni-core/tests/case_b_freeze.rs`, `crates/omni-scene/tests/scene_v3.rs`):
- speed cap per step and a clean stop at the target; no target = no motion;
- turn rate cap (1.5° per step at 90°/s), shortest arc through ±180°;
- turned box 4 × 2 at 45° = 4.24 × 4.24, at 90° = 2 × 4; a turn into a wall 0.2 away is refused and the heading kept;
- a mounted lamp follows translation and turn; a spot lights the ground ahead, not beside or behind, and the pool turns with the car;
- validation of spot, mount, pose and turn-rate limits; deterministic poses over 240 steps;
- v3 fields build, v1/v2 files with v3 fields are `NeedsV3`, version 4 is unknown;
- a driven car turned to 90° at run time renders the same text frame as a static car loaded with `yaw_deg: 90` (object-anchored marks, core6 rule kept).

## Not done here (owned by the next items, see the ownership table in design.md)
- Light-cut fade (R13-5) and its >8-light moving-light test: rule and pass criteria frozen in design.md; not implemented.
- Vehicle scene with driven cars, the Rust follow controller and its target script; C++/Python replay; B1–B6 evidence.
- Runtime mount/spot changes through the ABI; oriented-box collision.
- `run_evidence.sh` not run (it rewrites committed evidence).

The frozen library sha256 in these runs identifies this build dir only (R13-9).
