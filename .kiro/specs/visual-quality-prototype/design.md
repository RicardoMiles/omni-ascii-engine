# Design — visual quality prototype (frozen T1 contracts)

Frozen 2026-12-03 by the main integrator (chat-17-1796323802): commits eae9393/17ac85f/8729d39 at 21:30:32 UTC, self-shadow rule 266ca1d at 21:31:41 UTC (git commit times).
Total acceptance is engine-delivery F1–F8; V1–V9 is a milestone. Performance
is NOT MEASURED by user decision. ADRs: 0005 (visual geometry), 0006 (C ABI
facade v1; supersedes 0004's status).

## 1. Pipeline
Scene/asset JSON → `omni_scene::load_path` → `World` (collision boxes + visual
instances + surfaces + lights) → `Simulation::step` (fixed 1/60 s; walk
distance → `Pose`) → `render`: per entity, covered cells from
`World::visual_bounds`; per cell ray → `SurfaceHit` (nearest, carve parts
subtracted) → `irradiance` (ambient + point lights, falloff, N·L, shadow
segment via `occluded`, see §5 self-shadow rule) → `ProcMaterial::shade` → glyph + RGB in
`CharacterFrame` → desktop / CLI / FFI. No 3D colour framebuffer, no
screen-space pass over frame colours (ADR 0005 rules).

## 2. Visual shapes vs collision (`omni-core/src/shape.rs`)
- `Entity.aabb` stays the collision/occupancy proxy. `World::attach_visual(id,
  VisualInstance { asset, offset, yaw })` draws a `VisualAsset` instead of the box.
- Anchor: asset origin = bottom centre of the collision box + `offset`,
  rotated by `yaw` about +Z (`World::visual_anchor`).
- `VisualAsset::new(parts, walk)`: 1..=64 `Part { shape, material:
  SurfaceMaterialId, offset, rotation: Quat, role: Solid|Carve }`, at least
  one solid part. Shapes: `Box{half}`, `Wedge{half}` (gable, ridge along local
  X, apex at +z), `Ellipsoid{radii}`, `Cylinder{radius, half_height}` (Z),
  `Cone{radius, half_height}` (apex +z). `Shape::intersect(origin, dir) ->
  Option<Span{t_in,n_in,t_out,n_out}>` in part-local space (core-visual).
- Carve parts subtract from the asset's solid union; the exposed cavity wall
  uses the carve part's material.
- `World::visual_bounds(id)`: posed visual bounds in world space, or the
  collision box when no visual. The renderer MUST use it for covered cells.
- Limits: `MAX_PARTS` 64, `MAX_VISUALS` 1024, `MAX_SURFACE_MATERIALS` 256.

Reference dimensions expressible with original assets (no copied designs):
| Need | Expression |
|---|---|
| Steep pitched roof | `Wedge` with tall `half.z`, rotated for ridge direction; overhang beyond the collision box is allowed |
| Arched warm window/door | wall `Box` + `Carve` box + `Carve` cylinder (rotated about X) for the arch top; emissive `Box`/`Cylinder` glass inset with `emissive > 0` plus a `PointLight` inside for spill |
| Thin railings / posts | thin `Cylinder`/`Box` parts in one asset (one entity, many parts) |
| Grass, plants, crowns | clustered `Ellipsoid`/`Cone` parts, `Pattern::Strands`, carve notches |
| Character | parts: boots, legs, torso (`Cone`/`Ellipsoid`, `Rows` folds), arms, head, hat brim (flat `Cylinder`) + crown, held prop (thin `Box`/`Cylinder`) listed in the arm joint's `parts` |

## 3. SurfaceHit (`omni-core/src/surface.rs`)
`SurfaceHit { t, pos, normal (world, unit), object, part: Option<u16>,
material: Option<SurfaceMaterialId>, local (asset-local position) }`. `None`
part/material = round-1 box. `raycast(world, ray, t_min, t_max)`: nearest
hit; ties within `DEPTH_EPSILON` → lower `ObjectId`, then lower part.
`occluded(world, from, to, ignore)`: solid geometry blocks the open segment;
only entities whose visual bounds meet the segment are tested.

## 4. Procedural material (`omni-core/src/shading.rs`)
`ProcMaterial { ramp (1..=16 printable ASCII, dark→bright), dark, lit, bg,
pattern: Noise|Rows{period}|Bricks{width,height}|Strands, feature (world
units), variation 0..=1, seed, anchor: Object|World, emissive 0..=1 }`.
`shade(&hit, light: Vec3 linear RGB) -> (glyph, fg, bg)`: glyph from ramp
by lit brightness + anchored texture (+ normal for directional marks), fg =
lerp(dark, lit) × light colour; deterministic, no randomness beyond `seed`.
Texture is anchored in `hit.local` (Object) or `hit.pos` (World), never in
screen cells. `Cell.fg/bg` are RGB, so lit colours are written directly;
the u8 `Palette` remains for v1 face materials only.

## 5. Light (`omni-core/src/light.rs`)
`PointLight { pos, color, intensity 0..=16, radius > 0, shadows, enabled }`,
`Ambient { color, intensity }` (default white 1.0), `MAX_LIGHTS` 8.
`World::{add_light, set_light, lights, set_ambient, ambient}`,
`Simulation::set_light` (runtime toggle for FFI/desktop).
`irradiance(world, hit)`: ambient + Σ enabled lights × falloff(distance,
radius → 0 at radius) × max(N·L, 0) × (shadows ? !occluded : 1). Emissive
surfaces glow themselves but light nothing; spill needs a `PointLight`.

Self-shadow rule (supervisor interface review, frozen): the shadow segment
starts at `hit.pos + hit.normal * SHADOW_EPSILON` (`light::SHADOW_EPSILON` =
1e-3 world units) and ends at the light; `irradiance` calls `occluded(world,
start, light.pos, None)`, never `Some(hit.object)`, so eaves, recess walls
and limbs of the same asset shadow it. Required core-visual test: one
composite asset (roof overhang over its own wall) leaves a wall point
unlit by a light above the roof, while an unoccluded control point on the
same wall (or with the overhang removed) is lit.

## 6. Rig (`omni-core/src/rig.rs`)
`WalkCycle { joints: Vec<Joint{parts: Vec<u16>, pivot, axis, amplitude rad,
phase cycles}>, stride (units per cycle), bob }` lives on the `VisualAsset`.
`WalkCycle::pose(distance) -> Pose { rotations per joint, lift }`: rest at 0,
periodic in `stride`. The simulation accumulates walked distance on fixed
steps for entities with a rigged visual and calls `World::set_pose(id, pose,
yaw)` (pub(crate); yaw faces the move direction). Never wall time or frame count.

## 7. Scene schema v2 (`omni-scene`)
- `version` 1 or 2 (`MIN_SCHEMA_VERSION..=SCHEMA_VERSION`). A v1 file using
  any v2 field → `SceneError::NeedsV2(field)`.
- v2 top-level adds `uses` (asset library paths relative to the scene),
  `surfaces`, `assets`, `lights`, `ambient`; entities add `visual {asset,
  offset, yaw_deg}`. Asset libraries: `{ "schema": "omni-assets", "version":
  1, "surfaces": [...], "assets": [...] }` under `assets/models/`. Part
  names are referenced by `walk.joints[].parts`; parts take `rotation_deg`
  XYZ Euler and `role: "solid"|"carve"`.
- Entry points: `load_path(path) -> LoadedScene { desc, world }` (front ends
  use this), `build_world_with_assets(scene, libs)`, `load_assets(text)`.
  `load`/`build_world` keep their signatures.
- Rule: a scene without v2 content builds exactly the round-1 world, so v1
  scenes render byte-identical. `crates/omni-scene/tests/golden/` is never
  re-blessed; v2 goldens go in a new `tests/golden_v2/`. The spatial-test
  bridge occlusion test stays required.

## 8. External facade / C ABI v1 (`crates/omni-ffi`, ADR 0006)
One opaque `OmniEngine*` (scene + simulation + camera + last frame). Symbols:
`omni_abi_version`, `omni_status_name`, `omni_last_error_message`,
`omni_engine_load_scene_path`, `omni_engine_load_scene_json`,
`omni_engine_destroy`, `omni_engine_step`, `omni_engine_tick`,
`omni_engine_set_input`, `omni_engine_camera_{pan,zoom,reset}`,
`omni_engine_light_count`, `omni_engine_light_set`, `omni_engine_render`,
`omni_engine_frame_size`, `omni_engine_frame_read_cells` (`OmniCell`, 16
bytes), `omni_engine_frame_read_text` (same bytes as `CharacterFrame::to_text`).
Status codes 0 OK, 1 NULL, 2 INVALID_ARG, 3 SCENE, 4 IO, 5
BUFFER_TOO_SMALL, 6 NOT_FOUND, 7 PANIC, 99 UNIMPLEMENTED (skeleton only).
Thread-local last error; checked lengths; `catch_unwind` at every entry; no
unwinding into C++; destroy is null-safe. The facade calls `load_path`,
`Simulation`, `Camera`, `render` — never a second renderer. C++ =
header + move-only RAII; Python = ctypes package with context manager.
Parity (F6): same scene/seed/input/steps → identical `frame_read_text` in
Rust, C++ and Python.

## 9. Ownership (four parallel packages + display + integrator)
Each worker creates its own worktree: `git worktree add .worktrees/<dir>
-b <branch> main` from the T1 commit (display keeps its existing one).
No two workers edit one file; no shared index; workers never push or
commit to main. A worker that needs a frozen signature changed reports a
`question`; it does not edit integrator files.

| Package / branch / worktree | Owns (edit) | Must not edit |
|---|---|---|
| Integrator (main) | `Cargo.toml`, `Cargo.lock`, `crates/*/Cargo.toml`, `omni-core/src/{lib,error,types,world}.rs`, `omni-scene/src/{lib,schema,error}.rs`, `omni-core/tests/api_shape*.rs`, `omni-scene/tests/api_shape.rs`, `docs/adr/**`, specs design/tasks, `docs/reports/**` acceptance/logs, `README.md` | — |
| core-visual · `wt/vq-core` · `.worktrees/vq-core` | `omni-core/src/{shape,surface,light,shading,render,material,camera}.rs` (bodies + private helpers), new `omni-core/tests/visual_*.rs`, `examples/visual_probes.rs` (Rust-API probe renders), probe evidence under `docs/reports/visual-quality-prototype/probes/` | `rig.rs`, `simulation.rs`, `world.rs`, scene/CLI/desktop/assets |
| content + rig · `wt/vq-content` · `.worktrees/vq-content` | `omni-core/src/rig.rs` (`pose`), `omni-core/src/simulation.rs` (walk distance, facing, `set_pose` calls only; existing collision behaviour unchanged), `omni-scene/src/{load,visual}.rs`, `omni-scene/tests/**` except `api_shape.rs` and `golden/`, `assets/**` (original models, v2 scenes, lamp on/off/blocked variants, second layout), `crates/omni-cli/**` (v2 via `load_path`, frame-sequence export), `examples/render_scene.rs`, evidence under `docs/reports/visual-quality-prototype/frames/` | core-visual files, `world.rs`, `tests/golden/` |
| display · `wt/vq-display` · `.worktrees/vq-display` (already running) | `crates/omni-desktop/**` (fit/DPI, letterbox, whole-cell pan, `--dump-seq`; switch loading to `omni_scene::load_path` so v2 `uses` resolve) | everything else |
| FFI + C++ · `wt/ffi-cpp` · `.worktrees/ffi-cpp` | `crates/omni-ffi/src/**`, `crates/omni-ffi/tests/**`, `bindings/cpp/**` (C header, RAII `omni.hpp`, example, build script, tests) | Cargo manifests (ask integrator), core/scene |
| Python · `wt/py` · `.worktrees/py` | `bindings/python/**` (ctypes package, context manager, errors, example, tests, README) | everything else; works against the frozen §8 symbols, runs for real after `wt/ffi-cpp` merges |

## 10. Integration order and checkpoints
1. R2a checkpoint (core-visual, first): `Shape::intersect` for all five
   primitives + carve, `raycast`, `render` using `visual_bounds` and a flat
   per-part shade, v1 goldens unchanged. Integrator merges to main at once.
2. Content works immediately on loader/validation/rig/simulation/asset JSON
   (all compile against the frozen stubs), rebases on R2a, then tunes looks
   with real frames.
3. FFI/C++ merges whenever green (works on v1 scenes now). Python merges
   after it, with real runs against the built library.
4. Core-visual R2b: `irradiance`, `occluded`, `shade`. Display merges when
   its V6 checks are recorded. Integrator merges serially, real-time commits,
   records each in the execution log; first usable improved build gets a
   non-moving tag per engine-delivery D6.
5. A runnable entry point comes first: `cargo run --release -p omni-desktop
   -- assets/scenes/<scene>.json` must keep working at every merge (the
   supervisor checks real keyboard/mouse through the UI).

## 11. Plan-review responses (`.local/review/vq-plan-review.md`)
Reviewer algorithms and caps are suggestions; the bar is steering + requirements.
| Point | Response |
|---|---|
| P1 content waits on core | Adopted: R2a checkpoint (§10.1). |
| P2 owners of loader/rig/simulation/CLI | Adopted with change: CLI goes to content (display brief is desktop-only); table §9. |
| P3 rig location | Adopted: `omni-core/src/rig.rs`, pose from walked distance (§6). |
| P4 visual bounds | Adopted: `World::visual_bounds`, test in `api_shape_v2.rs`; render must use it. |
| P5 v1 goldens | Adopted: byte-identical, never re-blessed, v2 goldens separate (§7). |
| P6 light bound | Adopted: `MAX_LIGHTS` 8, radius, bounded shadow candidates; sample scenes must render `truncated == false`. |
| P7 texture swim | Adopted in part: world-unit `feature`, whole-cell desktop pan (display), one-cell-pan shift test (core-visual); zoom judged by viewing. |
| P8 native rules | Adopted: in ADR 0005. |
| P9 desktop vs headless aspect | Adopted: scene `char_aspect` is the one source; desktop fits/letterboxes without clipping. |
| P10 lamp toggle | Adopted: data variants (on/off/blocked scenes, content) plus runtime `Simulation::set_light` for FFI/desktop. |
| P11 continuous evidence / real input | Adopted: CLI and desktop sequence export; supervisor (Codex) does real keyboard/mouse via the UI; scripted input reported separately. |
| P12 reference access | Superseded: supervisor viewed the reference (`docs/reports/engine-delivery/visual-gap.md`). F2 needs a new-build comparison. |
| P13 history/V9 | Adopted: prep docs committed first (7e0ad4e); reports/ADR owned by integrator. |
| P14 palette vs RGB; parts not entities | Adopted (§4, ADR 0005). |

## 12. Binding integration bar (supervisor `docs/reports/engine-delivery/binding-review-plan.md`)
FFI/C++ and Python merges are integrated as code when green, but F4/F5/F6
count only when: all declared ABI functions are implemented (no
`OMNI_E_UNIMPLEMENTED`/`todo!` reachable from release examples); Rust, C++ and
Python each load the same v2 scene with an external asset library, a
controlled character and a point light (plus a v1 smoke run); movement,
pan/zoom/reset and light on/off visibly change output; parity compares frame
size and every cell's glyph, fg, bg, object and depth (documented float and
empty `+inf` handling), not text only; ABI version and `OmniCell` size/offsets
are checked from C++ and ctypes; invalid path/JSON/UTF-8/index/non-finite
input and too-small buffers return defined errors with messages; C++ moves and
Python close/context-manager/use-after-close are defined and tested.
