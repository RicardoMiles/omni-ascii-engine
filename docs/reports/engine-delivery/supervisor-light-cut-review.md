# Supervisor review — equal-contribution light-cut failure

2026-12-04 midday, code inspection of in-flight wt/vq-core7 and frozen engine-delivery/design.md / ADR 0007. This is a mathematical counterexample to the draft, not a measured runtime or visual result, and not a performance study.

Draft rule: retain strongest eight contributions a, let cut be ninth contribution; w = smoothstep(0,1,(a-cut)/(0.25*cut)), or 1 when cut is zero. If nine positive contributions are equal, all eight retained weights are zero. With eight unit contributions direct irradiance is 8 (same color, unobstructed); adding the ninth equal light produces 0 direct irradiance. Ambient remains. Twelve equal lights fail the same way. Near equal contributions can collapse brightness even without a ranking jump.

Supervisor sent this finding to the existing conductor, core7 and integrator through conductor coordination. Requested correction of design/ADR before accepting successor: equal/near-equal 9/12-light correctness regressions; adding a light must not zero all direct illumination; motion/ranking continuity and shipped twelve-light Case A visual checks. The eight-shadow limit is an implementation decision, not permission to fail basic lighting behavior. A bounded all-light evaluation or justified alternative can be chosen by integrator/core owner; no second worker or performance benchmark.

Status: OPEN pending revised code/tests/evidence. Do not mark the draft safe just because its swap discontinuity is smaller. Existing demo-vq-7 stays intact; it predates this unmerged fade draft.
