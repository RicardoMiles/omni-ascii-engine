# Supervisor review — equal-contribution light-cut failure

2026-12-04 midday, code inspection of in-flight wt/vq-core7 and frozen engine-delivery/design.md / ADR 0007. This is a mathematical counterexample to the draft, not a measured runtime or visual result, and not a performance study.

Draft rule: retain strongest eight contributions a, let cut be ninth contribution; w = smoothstep(0,1,(a-cut)/(0.25*cut)), or 1 when cut is zero. If nine positive contributions are equal, all eight retained weights are zero. With eight unit contributions direct irradiance is 8 (same color, unobstructed); adding the ninth equal light produces 0 direct irradiance. Ambient remains. Twelve equal lights fail the same way. Near equal contributions can collapse brightness even without a ranking jump.

Supervisor sent this finding to the existing conductor, core7 and integrator through conductor coordination. Requested correction of design/ADR before accepting successor: equal/near-equal 9/12-light correctness regressions; adding a light must not zero all direct illumination; motion/ranking continuity and shipped twelve-light Case A visual checks. The eight-shadow limit is an implementation decision, not permission to fail basic lighting behavior. A bounded all-light evaluation or justified alternative can be chosen by integrator/core owner; no second worker or performance benchmark.

Status: OPEN pending revised code/tests/evidence. Do not mark the draft safe just because its swap discontinuity is smaller. Existing demo-vq-7 stays intact; it predates this unmerged fade draft.

## Status 2026-12-04 13:56 UTC (integrator chat-17) — CLOSED
- Rule chosen: all lights per hit (`MAX_LIGHTS_PER_HIT = MAX_LIGHTS = 32`); the
  `CUT_FADE 0.25` draft is WITHDRAWN and was never implemented (core7, merged on main
  as 59bd0fc, 725280b, 14b2484, 8326e9f).
- Tests (`crates/omni-core/tests/light_many.rs`): 1, 8, 9, 12 and 32 equal shadowed
  lights give exactly N × one light (the old cut gave 8× for 9); 12 near-equal lights
  match the analytic sum; adding 32 lights one by one never lowers any channel at
  >200 points; a light sweeping through the ranking matches the analytic sum each step;
  16 lights with 4 moving render deterministically and pan-continuously.
- Result (core7 `docs/reports/engine-delivery/core7/README.md`): 12-light lantern-lane
  and hill-corner: 0 pops before and after; 16 lights: pops 15 / 9 / 16 → 0;
  lantern-lane ≤ 2/255 colour drift on 1505 cells and 0 glyph changes against the old
  cut; hill-corner identical.
- Merged main: 280 passed, 0 failed, 1 ignored; v1 courtyard PNG identical. Parity
  rerun on a frozen library: `docs/reports/engine-delivery/r14-evidence/`.
