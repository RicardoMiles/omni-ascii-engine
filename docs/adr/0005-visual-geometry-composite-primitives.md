# ADR 0005 — Visual geometry: composite analytic primitives, separate from collision

Status: accepted (round 2 T1, 2026-12-03). Extends ADR 0002; ADR 0001 (native
character pipeline) is unchanged.

## Context
Round 1 drew each entity as its collision AABB with one fixed glyph per face.
The reference (viewed by the supervisor, `docs/reports/engine-delivery/visual-gap.md`)
needs steep pitched roofs, arched warm-lit openings, thin railings, plants,
and a character with a wide-brim hat, clothing folds, swinging limbs and a
held prop. Steering forbids a 3D colour framebuffer and asks for the simplest
fitting representation, with visual and collision proxies independent.

## Decision
- An entity keeps its AABB for collision/occupancy. It may carry one
  `VisualInstance` of a reusable `VisualAsset` that is drawn instead of the box.
- A `VisualAsset` is up to 64 `Part`s, each an analytic primitive (`Box`,
  `Wedge` gable prism, `Ellipsoid`, `Cylinder`, `Cone`) with offset, unit
  quaternion rotation, a `ProcMaterial` id and a role. `Carve` parts subtract
  from the asset's solid parts (CSG difference), giving arch openings,
  window recesses and notched crowns. Primitives return entry/exit `Span`s so
  the difference is exact along each cell ray.
- Rigged assets add a `WalkCycle`: joints move named groups of parts (a leg;
  an arm plus its held prop) about a pivot; the pose is a pure function of
  distance walked on fixed steps.
- The renderer picks covered cells from `World::visual_bounds` (posed visual,
  never the collision box), casts the cell ray in asset-local space, and
  writes the hit into `CharacterFrame` through `SurfaceHit` → `irradiance` →
  `ProcMaterial::shade`. Entities without a visual take the round-1 path
  unchanged, so v1 scenes and their goldens stay byte-identical.

## Native-character rules (binding on the core-visual worker)
- Coverage sampling, if used, is a small fixed number of sub-rays per cell
  aggregated straight into that cell's glyph/colour; no sub-cell buffer
  outlives the cell.
- No screen-space pass over frame colours (bloom, blur, glow spread). Light
  falloff is evaluated at the 3D hit point.
- Any light cache is keyed on world/object surface positions, never screen cells.
- A lamp body changing colour alone is not lighting.

## Alternatives
- Sparse local voxels: simple hits and notches, but slopes, arches and thin
  rails alias into stairs at the scales the reference shows, and assets get
  heavy to author by hand. Rejected for now; can be a later primitive kind.
- One entity per detail: fills `Limits::HARD.max_entities` and the global
  entity loop; rejected. Parts are children of one entity.
- Triangle meshes: arbitrary mesh import is out of scope this round.

## Cost
CSG spans and per-part transforms add code in `shape.rs`/`render.rs`.
Performance is NOT MEASURED this round (user decision). Bounds are capped by
`MAX_PARTS`, `MAX_VISUALS`, `MAX_LIGHTS` and the existing `MAX_RAY_TESTS`.

## Verification
`crates/omni-core/tests/api_shape_v2.rs` (contracts), per-primitive span
tests and an overhang-outside-collision-box render test (core-visual), v1
goldens unchanged, actual viewed full/close/continuous frames (V2–V5, V8).
