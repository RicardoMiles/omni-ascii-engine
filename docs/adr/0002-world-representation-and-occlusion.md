# ADR 0002 — World representation and per-cell occlusion

Status: accepted (P0, 2026-12-03)

## Context
A2 needs true 3D relations (same XY different Z, bridge over/under, swap
order invariance). A7 needs bit-identical frames for identical inputs. A9 needs
~1 000 entities at 160×90 within 16.7 ms p95 (core).

## Decision
- World = list of axis-aligned boxes (`Entity { id, aabb, material, motion, kind }`)
  in a right-handed, Z-up frame, 1 unit = 1 tile. `ObjectId` = insertion index.
- Camera = orthographic, basis derived from yaw/pitch (default 45° / 35.264°),
  with `zoom` (columns per unit) and `char_aspect` (cell height / width).
  The oblique angle lives only in the camera.
- Visibility: for each entity, project the 8 AABB corners to a cell rectangle;
  for each covered cell, cast that cell's centre ray (direction = forward) and
  slab-test the AABB; keep the hit if it is nearer than the cell's stored depth.
- Tolerances: `HIT_EPSILON = 1e-5`, `DEPTH_EPSILON = 1e-4`. If two depths are
  within `DEPTH_EPSILON`, the lower `ObjectId` wins; within one box, ties on the
  entering face use priority Top > SideX > SideY > Bottom.
- The frame's cells are the depth buffer; no per-frame allocation.

## Alternatives
- Ray per cell against every entity: simple but 14.4 M tests per frame at
  160×90×1 000. Rejected as default; equivalent results, kept as a test oracle.
- Dense voxel grid with DDA: fast traversal, but fixes resolution and memory
  for large sparse worlds; deferred until scenes need it.
- Sort by ground Y / painter's order: rejected (order dependent, A2).
- BVH: unnecessary at 1 000 boxes before measurement; revisit after A9 data.

## Cost
Boxes only (no slopes or meshes). Projected rectangles overestimate thin
diagonal boxes, so some ray tests miss; acceptable until measured.

## Verification
Fixtures in `crates/omni-core/tests/render_*`: swap order, same XY different Z,
bridge deck, intersecting boxes, cell-edge rays, repeated-run determinism.
Bench via `omni-cli bench` on `assets/scenes/bench-1000.json`.
