# Continuous delivery tasks

## Tonight's checklist — 2026-12-04 evening (integrator chat-17, 20:45 UTC)
Scope: `.kiro/steering/release-validation.md`. Character detail is DEFERRED; long-term F2 stays FAIL.
- [x] desktop `--pose-script` (41baa32); content11 (f6cc67b); caseb2 (bcee2b0); content12 (0d078d5, chosen by the user)
- [x] core8 REVERTED (efa1ac3): frames about 3.6x slower, too slow for a real window. Its turn-flicker gain (29.9 → 16.4) is NOT in demo-vq-9. Branch `wt/vq-core8` (e7ecfe7) kept for a later fix. R14-7 beam-edge flicker and static A-B-A stay open.
- [ ] candidate `.app`s (hill-corner, lantern-lane, case-b-drive with pose replay) built and reported
- [ ] one fmt/clippy/test/release run on the final source hash
- [ ] one three-language per-cell check: Case A and moving Case B with car lamps
- [ ] 10 s+ continuous video watched (Case A walk; Case B turn, follow, moving lamps, loop seam)
- [ ] same-view comparison with demo-vq-8, every regression named
- [ ] supervisor real-window results (pan, zoom, wheel, reset, resize, character control, Esc, Case B loop)
- [x] USER chose content12 ("就用新版", 20:5x UTC): 0d078d5 stays; the coat same-glyph patch trade-off (66 → 105) is accepted as known; character detail moves to the next stage.

## User model override — 2026-12-04

User explicitly requested the 1x model to reduce usage. Use **auto (1.0x credit multiplier)** for this project's conductor and all existing implementation/review workers. This supersedes the previous mandatory claude-opus-5.5 requirement and the IAM model gate; do not apply the change globally to unrelated projects. Auto is provider routing, not a guaranteed specific model or token reduction. Continue existing worktrees and preserve unfinished edits; no duplicate workers. Prioritize actual implementation and targeted validation, avoid repeated unchanged polling/full-suite reruns. Quality acceptance remains F1–F8/B1–B6; no performance/cost benchmarking. Do not purchase credits or enable overages.

## Model gate after IAM switch — 2026-12-04 18:42 UTC

IAM login is complete and Crew showed 996 credits remaining. However, both its session picker and full Selectable Models list advertise only auto, claude-sonnet-4.5, claude-haiku-4.5, deepseek-3.2, minimax-m2.5, minimax-m2.1, glm-5 and qwen3-coder-next; claude-opus-5.5 is absent. Sending the resume message triggered an unexpected automatic switch from the previous Opus selection to auto. Supervisor stopped that turn after read-only work-ledger/git/resource checks were visible; no completed implementation is claimed. The mandatory Opus instruction has not been relaxed. Do not resume auto or another model without user choosing the change. Account restored is not equivalent to required model available.

## Account restored — 2026-12-04 18:41 UTC

User explicitly requested IAM login and approved Okta. Crew now explicitly runs as Company SSO / IAM Identity Center (not the separate Google CLI account). Live Crew account UI shows KIRO PRO, 4/1000 used, 996 remaining, overage used 0. This supersedes the earlier active-account quota block; the Google kiroween26 grant remains exhausted. No paid upgrade or overage setting changed. Resume the existing conductor/integrator/worktrees on claude-opus-5.5; verify actual new tool execution, not task-board status alone. Existing recovery snapshots and quality gates remain valid.

## Latest status — 2026-12-04 16:42 UTC

Kiro execution is BLOCKED by active account quota (UI: KIRO FREE 50/50, remaining 0), not completed. Do not repeat failed retries or silently change accounts/models. Preserve dirty main and existing worker ownership. Stable origin demo-vq-8 = ee41f6f, delivery/demo-vq-8 = b7d804f, directly verified. R14 merged core7/content10 and dynamic three-language replay; earlier descriptions of core7/content10 as pending are historical. F2 remains FAIL.

Resume existing integrator desktop pose replay, caseb2 framing/turn readability, core8 stability, content12 walking churn/figure quality; then frozen integration, fresh continuous evidence, real input and successor tag. No duplicate workers. Detailed evidence, recovery snapshot and ownership handoff: `docs/reports/engine-delivery/supervisor-2026-12-04-afternoon.md`. Four-hour supervisor remains enabled. Requirement/design contracts unchanged.

Status: implementation/supervision resumed by latest 2026-12-04 user instruction. Automation ACTIVE; independent Codex goal tool still paused, restoration unverified. Current N1–N5 supersedes stale operational states below. Midday initial main 45a4d71, stable demo-vq-7 at 77dbb2c verified on origin. New commits actual time.

## Current queue — after morning review

- [x] N1 (done 2026-12-04 at fc78ebe, integrated through 77dbb2c; Python 3.9.6 and 3.12.8 executed; `docs/reports/engine-delivery/r12-evidence/README.md`) Existing integrator finishes Python 3.9 real-example compatibility and frozen-library binding runs; review/integrate display2 1383cf7. Record exact commit, supported versions actually executed and real outputs. Preserve current main bindings edits; no duplicate worker.
- [x] N2 scoped integrated hill-corner 77dbb2c OS check, 2026-12-04 midday: attach/view, minus alone, wheel alone, R/Left pan, L-held controlled movement, drag resize, Esc exit observed. `docs/reports/engine-delivery/supervisor-2026-12-04-midday.md`. Not all inputs/layouts/successors; retain remaining checks under N5, not a total F3/F7 pass.
- [ ] N3 content9 45a4d71 improves brightness/roof proportion; F2 remains FAIL. wt/vq-core7 now fixes >8-light cut discontinuity on moving lights and shipped 12-light Case A scenes. Independent review of full/character/asset close-ups and motion; repeat-pattern slab coats and articulation remain visual concerns after brighter lighting.
- [ ] N4 freeze DONE (910e8a3..dd542d8, ADR 0007, design contract, evidence case-b/freeze). wt/vq-content10 now builds driven scene, deterministic Rust follow controller/pose script, mounted lamps and dense motion evidence. Integrator drives identical script in C++/Python; B1–B6 remain unaccepted until real evidence. Reuse exact frozen API/numeric limits; no duplicate freeze or second renderer.
  R14 (2026-12-04 14:50 UTC, chat-17): core7 merged (59bd0fc..8326e9f, light-cut gate CLOSED in ee41f6f), content10 merged (fd47f6a, 61b1991); C++/Python replay of content10's script identical on case-b-drive and lamps-off; Case B rerendered on merged main; tag demo-vq-8 → ee41f6f. B1–B6 still not accepted; mp4 not rerendered after core7. `docs/reports/engine-delivery/r14-evidence/README.md`.
- [ ] N5 Integrate both cases, required checks and language examples serially on frozen artifacts; actual static/moving/OS input review; update F1–F8/B1–B6, visual-gap and demo index. Preserve tags; record actual remote refs. Failures trigger next package immediately.

Conductor chat-16-1796323599; integrator chat-17-1796323802. Existing workers keep files until explicit handoff. Record session/worktree, base/commit, commands/evidence and next step. Four-hour automation is fallback; do not wait for it or 11-hour UI backoff to integrate ready work. No performance/cost measurement.

## Historical execution log (evidence, not current queue)

- [x] D0 Activate expanded supervisor goal; update AGENTS/steering/current entry/roadmap and remove stage-only stop rules.
- [ ] D1 Resume existing Kiro workers and persist plan-review report; freeze visual and external facade contracts/ownership. Approval timeouts observed, not code failures.
  Freeze done 2026-12-03, commits 21:30:32–21:31:41 UTC (accepted at 310ab80) (integrator chat-17, main): visual contracts + schema v2 + C ABI v1 skeleton (`crates/omni-ffi`), ADR 0005/0006 (0006 supersedes 0004 status), ownership table `.kiro/specs/visual-quality-prototype/design.md` §9 for wt/vq-core, wt/vq-content, wt/ffi-cpp, wt/py (+ wt/vq-display). Plan review persisted at `.local/review/vq-plan-review.md` (ignored dir; answers in design §11). Four packages dispatched by the conductor on base 8729d39.
- [ ] D2 Integrate V1–V9 visual work with actual viewed full/close/continuous evidence, including material variation, light/occlusion, non-box assets and readable animated character.
- [ ] D3 Run FFI/C++ package, real scene example and errors/lifetime checks.
  2026-12-03 21:38 UTC: ABI v1 bodies integrated (f8a8669), Rust facade tests green. 21:43 UTC: C++ header/RAII/example/tests integrated (0b54ed5); build.sh green, Rust vs C++ cells identical on spatial-test (v1). v2 character+light scenario per design §12 pending R2b + content scene. Not done.
- [ ] D4 Run Python package, same-core scene example and errors/close checks.
  2026-12-03 21:40 UTC: ctypes package integrated (8ed5c81, fix e7889ae); 31 unittest run against real dylib, 0 failed, 1 skipped (no lit v2 scene). Scenario runs on a v2 scene pending per design §12. Not done.
- [ ] D5 Compare reference vs actual engine by dimensions and fix material gaps. Reference viewed by the Codex supervisor in the in-app browser 2026-12-03 ~21:20–21:22 UTC (`docs/reports/engine-delivery/visual-gap.md`): steep roofs, lit arches, rails/terraces, vegetation, wide-brim-hat character with folds, changing limb poses and a held object. Baseline judged substantially below. F2 NOT PASSED: needs a comparison against a new integrated build (full, close-ups, light on/off, >=10 s motion).
- [ ] D6 Preserve early stable demo hash/tag + running/recording/material index before 2026-12-04 22:00 London where possible. Continue remaining development without destroying stable checkout.
  2026-12-03 21:56 UTC: annotated tag `demo-vq-1` → 3c983847cc32c1eaa139057490f38836befee8f9 (not pushed). Index `docs/reports/engine-delivery/demo-index.md`. Visible gaps recorded there (very dark, faint spill, character unreadable at default zoom); F2 not passed.
- [ ] D7 Integrated checks and Rust/C++/Python parity, real input and visual review, final F1–F8 acceptance. Stop scheduler only after total achieved; otherwise keep objective active with concrete blockers.

Update each with owner, session/worktree, commit, commands, evidence, failure/next action. Do not reset existing completed work or reuse old evidence as new output. Stage completion triggers next package immediately.

## Status 2026-12-03 22:43 UTC (integrator chat-17)
- D2: integrated through 65a8108 (R2a, R2b, core2 repair, content tuning, display); V1–V9 table in `docs/reports/visual-quality-prototype/acceptance.md` (V6, V8 viewing still UNVERIFIED).
- D3/D4: C++ and Python real runs and parity identical at 65a8108 (`docs/reports/engine-delivery/r3-evidence/bindings-65a8108/`).
- D5: integrator observations of 65a8108 added to `visual-gap.md`; supervisor new-build comparison pending; F2 UNVERIFIED.
- D6: tags demo-vq-1 → 3c98384, demo-vq-2 → 65a8108; `demo-index.md`. Not pushed (Crew rule).
- D7: `docs/reports/engine-delivery/acceptance.md` F1–F8 written; independent review next.

## Status 2026-12-04 01:10 UTC (integrator chat-17, R5)
- core3 (7bc4a2f, eb29cea) and content2 (e1c13b9) merged; tag `demo-vq-3` → e1c13b9 (D6).
- R5 evidence `docs/reports/engine-delivery/r5-evidence/README.md`: full views, named close-ups,
  720-frame every-frame sequence with one camera step per frame, consecutive tiles (D2).
- Parity on all v2 scenes identical in Rust/C++/Python, including set_input on the hill-corner
  lamplighter (closes R4 F6-1) (D3/D4/D7).
- Open: F2 supervisor reference comparison, mp4 playback, real input on the new layouts. Performance NOT MEASURED.

## Status 2026-12-04 03:12 UTC (integrator chat-17, R7)
- R6 review committed (01f5bc1); R6-5/R6-6 fixed (0d74735).
- content3 (e2489f1) and core4 (83789f0, 19ad5f6) merged; tag `demo-vq-4` → 19ad5f6.
- Evidence `docs/reports/engine-delivery/r7-evidence/README.md`; parity identical on all v2 scenes.
- Open: F2 supervisor comparison, mp4 playback, real input on the new layouts. Performance NOT MEASURED.

## Status 2026-12-04 05:10 UTC (integrator chat-17, R9)
- R8 review committed (f5cf85d); R8-4/R8-5/R8-1 report fixes (b528f29).
- content4 (ec95aab) and core5 (74a202f, 16fd8c9) merged; tag `demo-vq-5` → 16fd8c9.
- Evidence `docs/reports/engine-delivery/r9-evidence/README.md`; parity identical on all v2 scenes; 249 tests passed.
- Open: F2 supervisor comparison, mp4 playback, real input on the new layouts. Performance NOT MEASURED.

## Status 2026-12-04 08:00 UTC (integrator chat-17, R11)
- R10 review committed (eb2978a); R10-5/R10-6 fixed (9686cf1); R10-4 report fixes and open gaps (3b40ec2).
- content5 (c00234c) merged; tag `demo-vq-6` → c00234c.
- Evidence `docs/reports/engine-delivery/r11-evidence/README.md`; parity identical on all v2 scenes incl. `--light` runs; 249 tests passed.
- Open: F2 supervisor comparison, warm rim on figures (8-light cap), mp4 playback, real input on the new layouts. Performance NOT MEASURED.
