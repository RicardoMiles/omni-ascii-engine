# ADR 0007 — Case B: driven pose with yaw, turning collision box, mounted and spot lights, schema v3, ABI revision 1

Status: accepted 2026-12-04 (integrator chat-17, item N4). Spec:
`.kiro/specs/engine-delivery/case-b-vehicle-follow.md` B1–B6. Inputs: the
content7 freeze needs in `docs/reports/engine-delivery/case-b/content/README.md`.

## Context
Case B needs a vehicle that moves and turns, a companion that follows it, and
headlamps that move with the car and light the ground ahead. At 4fe3604:
- An entity's only runtime heading was the walk rig's facing (`update_poses`,
  snapped to the move direction, no rate limit). Non-rigged visuals kept the
  `visual.yaw_deg` from load.
- The collision box is a fixed axis-aligned box; turning a 4.4 × 2.0 car by 45°
  leaves a stale box.
- Lights have a world position only, and light every direction.
- ABI v1 has no pose call. The C++ and Python wrappers check `omni_abi_version() == 1`.

## Decision
1. **Heading is world state.** Every entity has a heading (radians about +Z,
   0 = asset +X along world +X), read by `World::heading(id)` and
   `Simulation::entity_pose(id) -> EntityPose { pos, yaw }`, where `pos` is the
   bottom centre of the collision box. `attach_visual` sets it from the instance
   yaw; the walk rig and the driven motion update both together.
2. **`Motion::Driven { speed, turn_rate }`.** A caller sets a target with
   `Simulation::set_pose_target(id, EntityPose)` before a step. Each fixed step
   the entity turns toward the target yaw by at most `turn_rate · FIXED_DT`
   (shortest arc), then moves toward the target position by at most
   `speed · FIXED_DT` along the straight line, with the same per-axis swept
   collision as other movers. No target = stand still. The target persists until
   replaced. Following and path choice live in the caller (a sample controller),
   never in the core or the render loop.
3. **Turning collision box (exact AABB of the turned footprint).** A driven
   entity keeps its authored box as the footprint at yaw 0 (half-extents hx, hy,
   z range unchanged). After a turn its collision box is the axis-aligned bound
   of that rectangle turned by the heading:
   `half = (|cos|·hx + |sin|·hy, |sin|·hx + |cos|·hy)` about the same centre. This
   is conservative (a 45° turn of 4.4 × 2.0 gives 4.53 × 4.53). If the turned box
   would leave the world or overlap another solid entity, the turn is refused for
   that step (heading and box kept) and the move still runs.
4. **Mounted lights.** `World::set_light_mount(LightId, Option<LightMount { parent,
   offset }>)`: the light's position is `anchor(parent) + Rz(heading) · offset`,
   where the anchor is the bottom centre of the parent's box. It is recomputed when
   set and after every `Simulation::step`. The rest of `PointLight` (colour,
   intensity, radius, shadows, enabled) is unchanged and still set by `set_light`.
5. **Spot lights.** `World::set_light_spot(LightId, Option<Spot { dir, inner,
   outer }>)`. `dir` is in the parent's frame for a mounted light, world frame
   otherwise; `0 < inner ≤ outer ≤ π/2` (half-angles). The contribution is
   multiplied by `smoothstep(cos outer, cos inner, dot(−L, dir_world))`. The
   strongest-8 ranking uses the spot-weighted amount, so a light outside its cone
   costs one distance test and does not take a slot.
6. **Light budget unchanged:** `MAX_LIGHTS` 32 per world, `MAX_LIGHTS_PER_HIT` 8
   (core6). [WITHDRAWN 2026-12-04, see "Amendments"] Above 8 lights at a point, the cut must fade: each of the top 8 is
   weighted by `smoothstep((a − a₉) / (0.25 · a₉))`, `a₉` the 9th strongest
   amount, so a swap at the cut is continuous (R13-5; implemented by the core
   motion/lights item, test spec in design.md). No shipped scene has more than 8
   lights today.
7. **Scene schema v3.** `version: 3` adds `motion.type = "driven"` (`speed`,
   `turn_rate_deg`), `lights[].mount` (`entity` name, `offset`) and `lights[].spot`
   (`dir`, `inner_deg`, `outer_deg`). v1 and v2 scenes load and build exactly as
   before. A v1/v2 file that uses a v3 field is refused with `SceneError::NeedsV3`.
8. **ABI v1, revision 1 (additive).** `OMNI_ABI_VERSION` stays 1, so existing
   callers and wrapper checks keep working. New `omni_abi_revision()` returns 1.
   New calls: `omni_engine_set_pose_target(engine, object, x, y, z, yaw)`,
   `omni_engine_entity_pose(engine, object, OmniPose *out)` and
   `omni_engine_light_set_pos(engine, index, x, y, z)` (unmounted lights only). A wrapper that needs
   them checks `omni_abi_revision() >= 1`. The C++ and Python wrappers expose both.
   No v1 call changes signature or behaviour.

## Alternatives
- Oriented boxes (OBB, SAT) for collision: exact, but a new collision path and
  broadphase; deferred until a scene needs tight turning in narrow gaps.
- A circumscribed circle/square proxy: yaw-invariant, but much larger than the
  turned AABB along the car's length.
- Fields added to `PointLight` (mount, spot): breaks every `PointLight { .. }`
  literal in the crates, tests and the ABI struct; separate optional records do not.
- A direct `set_pose` that teleports: simpler, but then speed and turn limits
  and collision would live in each caller, and C++/Python could diverge.
- Bumping `OMNI_ABI_VERSION` to 2: breaks the shipped wrappers' equality check
  for no removed call.

## Costs
- One heading per entity and one optional mount/spot record per light.
- The turned AABB is up to √2× larger than the car; companions keep that gap.
- Spot cones use a fixed smoothstep edge; no light cookies or IES profiles.

## Verification
- Core tests (`crates/omni-core/tests/case_b_freeze.rs`): speed and turn-rate
  limits, shortest-arc turning, turned box size, refused turn when a wall is in
  the way, mounted light following translation and turn, spot cone lighting ahead
  and not behind, v1/v2 unchanged.
- Scene tests: v3 fields parse and build; the same fields in a v2 file are refused.
- ABI/wrappers: `ffi_api.rs`, `test_omni.cpp`, Python `test_engine.py` pose tests.
- Regressions: round-1 goldens, v1 courtyard PNG, three-language parity on a
  frozen library.

## Amendments
- **2026-12-04 13:20 UTC — `CUT_FADE 0.25` rule WITHDRAWN.** Decision 6's fade
  (`w = smoothstep((a − a₉) / (0.25 · a₉))`) gives every top-8 light weight 0
  when 9 or more contributions are equal, so adding a light removes all direct
  light (`docs/reports/engine-delivery/supervisor-light-cut-review.md`). It must
  not be implemented or rebuilt. core7 replaces it with a bounded scheme (all
  lights up to 32, or an energy-preserving approximation) and regression tests
  (9/12 equal and near-equal lights, irradiance never drops when a light is
  added, pan continuity, the 12-light Case A scenes). The rule it chooses is
  added here as a further dated amendment. Until then demo-vq-8 is not tagged.
- **2026-12-04 13:56 UTC — all-light rule chosen (core7, merged as 59bd0fc…8326e9f).**
  The withdrawn `CUT_FADE 0.25` rule is not implemented. Every light that
  reaches a surface point is evaluated with its shadow:
  `MAX_LIGHTS_PER_HIT = MAX_LIGHTS = 32` (`crates/omni-core/src/light.rs`).
  Why: with no ranking cut the direct light is the exact sum, so equal lights add
  up, adding a light never lowers irradiance, and a light crossing a rank cannot
  pop. Shadow work per point stays bounded by `MAX_LIGHTS` (32 bulb tests,
  not 8; cost NOT MEASURED). Rejected: top 8 shadowed plus the rest unshadowed
  (the pop moves into shadows and unshadowed light leaks through walls).
  Also in core7: a mounted light's parent entity is skipped in its shadow test,
  so a headlamp inside the car's nose lights the ground ahead (before it lit
  nothing). Tests: `crates/omni-core/tests/light_many.rs` (1, 8, 9, 12, 32 equal
  lights add up exactly; 12 near-equal lights; monotone when adding 32 lights;
  a light sweeping through the ranking; 16 lights with 4 moving: deterministic
  and pan-continuous), `case_b_headlamp.rs`. Evidence:
  `docs/reports/engine-delivery/core7/README.md`.
