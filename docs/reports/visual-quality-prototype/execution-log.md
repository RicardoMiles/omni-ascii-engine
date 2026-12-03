# Execution log — visual quality prototype (round 2)

All times are actual UTC. Round-1 date slots are exhausted (see
`docs/reports/execution-log.md`); every round-2 commit uses the real current
time, no `GIT_*_DATE` overrides. Performance is NOT MEASURED by user decision.
Total acceptance: engine-delivery F1–F8; supervisor log:
`docs/reports/engine-delivery/supervisor-log.md`.

## Timeline
- 18:50 — Integrator session chat-17-1796323802 (claude-opus-5.5) started T0.
  Base `main` = `origin/main` = `52da712`. Read AGENTS, steering, specs,
  kickoff/handoff, core and scene sources.
- 18:5x–21:20 — Stalled: tool approval prompts expired unanswered (600 s each);
  nothing written. Reported `blocked` (reason approval). Not a code failure.
- 21:20 — Supervisor docs (engine-delivery spec, roadmap, updated steering)
  handed back to the integrator. Trust approval mode verified ~21:21–21:22.
- 21:22 — Prep pack reviewed (`git diff --check` clean) and committed.
- 21:23–21:31 (commit times 21:30:32–21:31:41) — T1/D1 freeze: core visual contracts, schema v2, omni-ffi C ABI
  skeleton, ADR 0005/0006, design.md ownership. Checks: `cargo fmt --all --
  --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked` all green; `crates/omni-scene/tests/golden/`
  unchanged.

## Commits on main (real time)
| Commit | Summary |
|---|---|
| 7e0ad4e | docs: add engine-delivery spec, roadmap and round-2 steering |
| eae9393 | feat(core,scene): freeze round-2 visual contracts and scene schema v2 |
| 17ac85f | feat(ffi): add omni-ffi C ABI v1 skeleton |
| b87c278 | docs(reports): add supervisor log and reference visual-gap audit |
| 8729d39 | docs(spec): freeze round-2 design, ownership and D1 status |
| 5c7bcbe | fix(desktop): letterbox character grid instead of cropping; add --dump-sequence (cherry-pick of wt/vq-display bdbccd2; author time 21:24:44) |
| c1ee7c8 | docs(evidence): add V6 window-fit dumps, OS window capture and 10 s sequence sample (cherry-pick of af85d28) |
| 266ca1d | feat(core): freeze self-shadow rule for light occlusion |
| 310ab80 | docs(log): record round-2 freeze and display integration commits (D1 accepted here) |
| 24bc270 | build(desktop): add macOS app bundle with default scene and dense sequence video script (cherry-pick of wt/vq-display 78bd38f) |
| 5f7ffe6 | docs(evidence): add dense 600-frame V6 motion clips and stderr logs (cherry-pick of 624b80f) |

Display commits were integrated as a stage improvement per the supervisor's
V6 review; V6 and real input are still not PASS. After integration: fmt,
clippy -D warnings, 174 tests passed, release build OK (21:30–21:31 UTC).

## Workers
| Branch / worktree | Package | Status |
|---|---|---|
| wt/vq-display · .worktrees/vq-display | display (V6 fit/DPI, frame sequences) | running; bdbccd2 + af85d28 cleared for stage integration by supervisor |
| wt/vq-core | core-visual | to dispatch |
| wt/vq-content | content + rig + v2 loader + CLI | to dispatch |
| wt/ffi-cpp | omni-ffi bodies + bindings/cpp | to dispatch |
| wt/py | bindings/python (ctypes) | to dispatch |

## Serial integration (item it_3e1694f3)
Each merge: cherry-pick onto main (no merge commits), then `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`,
`cargo test --workspace --locked`, `cargo build --workspace --release --locked`.
- 21:36:11 (commit time) — wt/vq-display 78bd38f, 624b80f → 24bc270, 5f7ffe6; worker merge
  commit 5bbeb8e skipped. Checks green: 175 passed, 0 failed; release OK.
