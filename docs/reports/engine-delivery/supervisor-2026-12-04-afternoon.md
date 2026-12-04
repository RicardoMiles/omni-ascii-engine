# Supervisor check — 2026-12-04 16:42–16:50 UTC

## Blocking execution state (observed in Kiro Crew UI)
Conductor chat-16-1796323599 is interrupted after repeated monthly usage-limit errors. Account panel: QDefaultProfile, KIRO FREE, 50/50 credits, remaining 0, reset Jan 1 2027. No account/model/subscription/security changes made. Existing claude-opus-5.5 tasks are quiet; retrying cannot repair this allowance error. User action on the active account/available credits is required before Kiro can resume. This is an external block, not a user-requested stop; four-hour supervision remains enabled. Codex get_goal still reports paused; it has not been resumed by this check.

## Preserved deliverable and work
Main b17badb has unfinished desktop replay changes, specs/case-b-vehicle-follow.md and visual-gap.md changes. No overwrite, stash, reset, commit or integration was performed by this check. Integrator remains sole owner of those files and serial Git.
Direct git ls-remote verified demo-vq-8 peeled commit ee41f6f82992cb000032045d6a61a602731219fe and delivery/demo-vq-8 b7d804f8fe06b9785bcb51fd8349119acc8392e1. This is the stable delivery, not dirty main.
Local recovery snapshot: `.local/supervisor/2026-12-04-1642/manifest.json`; binary tracked patches plus untracked work (excluding Python caches) for main, vq-caseb2, vq-core8, vq-content12. It is a local recovery copy, not a committed deliverable.
content11 commit 07e20cc exists in its worktree but is not integrated into current main. caseb2 and core8 have real uncommitted source edits; content12 currently has report files only. Do not label them running based on old task-board text.

## Independent visual check this turn
Actually opened R14 `out/views-lantern-lane/character-f90.png`: recognizable hat, staff, coat and legs, but large repeated glyph areas, slab-like face and pole occluding figure remain. Opened `case-b/r14-merged/drive-f00420.png`: two identifiable cars and directional light pools, but cars occupy a small, dark part of a largely empty frame. These are actual stills; no continuous playback or OS input was newly tested. F2 remains FAIL, B motion acceptance remains open.
content11 README reports glyph-patch improvements but walking-character churn worsened 19.1% to 27.4%; numbers are worker evidence, not independent playback acceptance. Do not merge this as a complete motion-quality fix.
R14 evidence reports 280 Rust tests and three-language parity; this turn did not rerun those suites. No performance/cost measurement.
Hill-corner ee41f6f app executable SHA256 independently verified dc084bf4458875b99bc397d0e011129ec130b94bdfbb1cb15b704c3a0e0df39d. Run entry: `target/macos/Omni hill-corner ee41f6f.app`. Case B ee41f6f app still shows static start poses according to R14 evidence; use the documented pose replay/frame evidence for motion, not a claim that the app already drives.

## Resume queue and ownership
After account capacity is restored, existing conductor and integrator reread this report and the current spec entry. Do not create duplicate workers.
1. Integrator chat-17 finishes current generic desktop pose-replay work and bundles exact frozen app identities; actual OS input and continuous Case B playback must then be checked.
2. wt/vq-caseb2 finishes turn readability, framing and keeping both cars in view. wt/vq-core8 finishes thin-part glyph stability and static-light/pop regressions.
3. wt/vq-content12 fixes content11 walking churn without restoring flat repeated coat fields, then face/hands/legs and pole occlusion. Review content11 integration together with this regression.
4. Integrator runs appropriate correctness/parity checks on frozen artifacts, renders fresh >=10s motion after integration, preserves demo-vq-8, and creates a successor tag only with honest evidence.
Supervisor owns this report, steering current direction, specs entry, tasks current queue and ROADMAP update; those edits are handed to integrator for serial commit when runnable. Delivery has not been handed to a new executor. Kiro cannot acknowledge while quota-blocked.

## Video workflow update
User now requires all analysis/edit/render/export on Envision MacBook (M3 Pro); no Hackintosh dependency. Current source-machine report gives 100.109.23.33 / 192.168.1.212 and native Codex chat connectivity. Local SSH probes to both timed out; local tailnet tail7d2815.ts.net differs from remote-reported tail8a26c1.ts.net. Do not reuse old IPs or claim its ffmpeg environment has been inspected. This connection issue is separate from Kiro quota.

## Credit recheck — user correction, 2026-12-04
Live CLI identity and web account both use the Google account that redeemed the grant. The existing Crew account client returned authenticated GetUsageLimits data: kiroween26 bonus currentUsage=4000, usageLimit=4000, status=EXHAUSTED; regular plan used=50, limit=50. Installed Crew `_nested_bonuses` hides non-ACTIVE grants, explaining the 50/50-only UI. Earlier advice to switch accounts was not supported; the actual blocker is exhaustion of the redeemed grant as well as the free pool. No purchase, model change or account switch was made. Sanitized evidence: `credit-check-2026-12-04.json`. Local Crew logs total 3363.4997 credits for December and cannot reconcile all account-wide use; do not invent a breakdown for the difference.

## Account restored — 2026-12-04 18:41 UTC

User explicitly requested IAM login and approved Okta. Crew now explicitly runs as Company SSO / IAM Identity Center (not the separate Google CLI account). Live Crew account UI shows KIRO PRO, 4/1000 used, 996 remaining, overage used 0. This supersedes the earlier active-account quota block; the Google kiroween26 grant remains exhausted. No paid upgrade or overage setting changed. Resume the existing conductor/integrator/worktrees on claude-opus-5.5; verify actual new tool execution, not task-board status alone. Existing recovery snapshots and quality gates remain valid.


## Model gate after IAM switch — 2026-12-04 18:42 UTC

IAM login is complete and Crew showed 996 credits remaining. However, both its session picker and full Selectable Models list advertise only auto, claude-sonnet-4.5, claude-haiku-4.5, deepseek-3.2, minimax-m2.5, minimax-m2.1, glm-5 and qwen3-coder-next; claude-opus-5.5 is absent. Sending the resume message triggered an unexpected automatic switch from the previous Opus selection to auto. Supervisor stopped that turn after read-only work-ledger/git/resource checks were visible; no completed implementation is claimed. The mandatory Opus instruction has not been relaxed. Do not resume auto or another model without user choosing the change. Account restored is not equivalent to required model available.

## User model override — 2026-12-04

User explicitly requested the 1x model to reduce usage. Use **auto (1.0x credit multiplier)** for this project's conductor and all existing implementation/review workers. This supersedes the previous mandatory claude-opus-5.5 requirement and the IAM model gate; do not apply the change globally to unrelated projects. Auto is provider routing, not a guaranteed specific model or token reduction. Continue existing worktrees and preserve unfinished edits; no duplicate workers. Prioritize actual implementation and targeted validation, avoid repeated unchanged polling/full-suite reruns. Quality acceptance remains F1–F8/B1–B6; no performance/cost benchmarking. Do not purchase credits or enable overages.
