# Design — native character prototype

Status: P0 design, written before implementation (2026-12-03). It freezes the
shared types and algorithms so parallel workers can build against one contract.
Decisions with real alternatives are recorded in `docs/adr/0001..0004`. The
exact frozen Rust signatures are in `crates/omni-core/src` (types.rs, error.rs
and the module stubs) and are compile-checked by
`crates/omni-core/tests/api_shape.rs`.

## 1. Pipeline

```text
SceneDesc (JSON, omni-scene) ──build_world──▶ World (omni-core)
                                                │
                Simulation::step (FIXED_DT=1/60)│  motion + 3D AABB collision
                                                ▼
Camera (basis, pan, zoom, char aspect) ──▶ render(&World,&Camera,background: Cell,&mut CharacterFrame) -> RenderStats
                                                │  per-entity projected cell rect,
                                                │  per-cell ray ∩ AABB depth test,
                                                │  face → material glyph/colour
                                                ▼
                                         CharacterFrame (glyph, fg, bg, depth, object)
                                       ┌────────┴─────────┐
                              omni-desktop            omni-cli
                        fontdue glyph cache →     text / JSON export,
                        softbuffer pixels         regression, bench
```

No stage produces a 3D colour image. The only pixel buffer is the desktop
backend drawing already-chosen glyphs (ADR 0001).

## 2. Units and coordinates

- Right-handed, **Z up**, XY is the ground plane. 1 world unit = 1 tile edge
  (think 1 m).
- Positions are `glam::Vec3` (`f32`, re-exported as `omni_core::Vec3`). Every
  coordinate must be finite and `|v| <= MAX_COORD` (1.0e5); `Aabb.min <= Aabb.max`.
- Zoom, pan and frame size never change world or collision coordinates.

## 3. World representation (ADR 0002)

- `World` = bounds `Aabb` + `Limits` + `Palette` + `Vec<Material>` + `Vec<Entity>`
  + `revision: u64` (bumped on every mutation so the renderer may cache).
- `Entity { id: ObjectId, aabb: Aabb, material: MaterialId, motion: Motion,
  kind: EntityKind, label: Option<String> }`. `EntityKind::Solid` takes part in
  collision; `EntityKind::Decor` is rendered but never blocks.
  Sparse voxels are unit boxes; there is no separate voxel grid tonight.
- `ObjectId(u32)` = insertion index; dense, stable, never reused. Scenes assign
  ids in file (array) order. `MaterialId(u16)` = index into `World::materials()`.
- Hard caps (`Limits::HARD`): 100 000 entities, 256 materials, 256 palette
  colours, label ≤ 64 bytes, ≤ 64 waypoints. Exceeding one is
  `CoreError::LimitExceeded`, never a panic or an unbounded allocation.
- Read API the renderer uses: `entities() -> &[Entity]`, `entity(id)`,
  `bounds()`, `materials()`, `material(id)`, `palette()`, `revision()`.
  W1 never touches W2's collision internals; W2 may add a private broadphase.

### Validation split (A8)
- omni-scene: schema/version, JSON shape, unknown fields, unique names, name →
  id references, colour/glyph string syntax, input byte size.
- omni-core: every number (finite, ranges, `min <= max`, inside world bounds),
  limits, glyph range 0x20..=0x7E, palette indices, material/object ids.
  Errors are values; neither crate panics on input. Checks are not duplicated.

## 4. Camera (ADR 0002)

`CameraDesc { target, yaw, pitch, zoom, char_aspect }`, angles in radians.

- `forward = (cos p·cos y, cos p·sin y, −sin p)`; `right = normalize(forward × Z)`;
  `up = right × forward`. Defaults: `yaw = 45°`, `pitch = atan(1/√2) ≈ 35.264°`;
  the visible side faces are −X and −Y. Pitch is limited to (0°, 90°] tonight.
- The basis is derived from yaw/pitch at runtime, never stored in the world, so
  free rotation later only changes the camera.
- `zoom` = character columns per world unit (default 4.0, clamped to
  `[MIN_ZOOM, MAX_ZOOM] = [0.25, 64]`). `char_aspect` = cell pixel height / cell
  pixel width (default 2.0, range [0.5, 4]), independent of window pixels.
- Cell (col,row) centre, row 0 at the top, grid `W×H`:
  `sx = (col + 0.5 − W/2) / zoom`, `sy = −(row + 0.5 − H/2) · char_aspect / zoom`.
  `cell_ray(col,row,grid)`: `origin = target + right·sx + up·sy`, `dir = forward`,
  `t ∈ (−∞, ∞)`. Orthographic, no near plane; depth `t` is the signed distance
  along forward from the plane through `target`; smaller `t` = closer.
- `project(p, grid) -> Vec3(col, row, depth)` is the exact inverse (fractional
  cell coordinates), used to bin boxes.
- `pan(dx_cells, dy_cells)` moves `target` by `right·dx/zoom − up·dy·char_aspect/zoom`
  (screen-down positive dy). `zoom(f)` multiplies and clamps. `reset()` restores
  the construction `CameraDesc`. Pan deltas are whole cells from the front-ends,
  so cell-edge alignment is reproducible.

## 5. Per-cell visibility (ADR 0002)

`render(world, camera, background, frame)` clears the frame to the `background`
cell (`depth = +∞`, `object = None`; front-ends resolve it from the scene's
background `FaceStyle` and the palette), then for each entity in ascending `ObjectId`:
1. Project its 8 corners with `project`, take the covering cell rectangle
   `[floor(min), ceil(max))`, clamp to the grid; skip if empty.
2. For each cell in that rectangle cast that cell's ray (`cell_ray`, cell
   centre) against this AABB with the slab method. Hit when
   `t_near <= t_far + HIT_EPSILON`. The entering face is the axis of `t_near`;
   if several axes tie within `HIT_EPSILON` the fixed face priority is
   `Top(+Z) > SideX > SideY > Bottom(−Z)`.
3. Depth test against the frame cell: write if `t < cell.depth − DEPTH_EPSILON`,
   or if `|t − cell.depth| <= DEPTH_EPSILON` and `id < cell.object`.
   The result depends only on 3D geometry and ids, never on insertion or draw
   order.
4. Shade on write: the face selects a `FaceStyle` from the material (`top`,
   `bottom`, `side_x` for ±X, `side_y` for ±Y) and stores glyph + resolved
   fg/bg `Rgb`, `t` and the id. Face choice is the lighting model tonight.

The frame's own cells are the depth buffer, so no per-frame allocation happens
once the frame exists. Work is capped at `MAX_RAY_TESTS = 20 000 000` ray tests per
frame: when the next entity's covered cells would pass it, that entity and all later
ones are skipped and `RenderStats::truncated` is set (omni-cli `render` then fails
with an error; omni-desktop warns once). This bounds a hostile or oversized scene to
about 0.3 s per frame in release (review finding D2).

With the fixed oblique camera (pitch > 0) rays always point down, so `Bottom`
faces are never visible; `bottom` styles only matter for future cameras. Cost scales with covered cells, not cells × entities.
`RenderStats { visible_objects, cells_hit, ray_tests }` (visible = distinct ids
that own at least one cell) feeds A9.

Fixtures owned by W1: front/back swap, same XY different Z, bridge deck over a
passage, intersecting boxes, touching faces and cell-edge rays, determinism.

## 6. Materials and colour

- `Rgb { r, g, b }`; `Palette` 1..=256 colours; `FaceStyle { glyph: u8, fg: u8, bg: u8 }`
  with palette indices. Glyphs must be printable ASCII `0x20..=0x7E`.
- `Material { top, side_x, side_y, bottom }`; `Cell` stores resolved `Rgb`.

## 7. Simulation and collision (W2)

- `FIXED_DT = 1/60 s` is a constant; ticks are `u64` integers. `SimConfig { seed }`.
  `Simulation::step()` advances exactly one tick; headless runs take N ticks; the
  desktop accumulator (W4) clamps to `MAX_STEPS_PER_FRAME = 5`.
- `Motion::Static`, `Linear { velocity }`, `Waypoints { points, speed, looped }`,
  `Controlled { speed }`. `Simulation::set_input(id, Input { move_dir })` drives a
  `Controlled` entity (move_dir normalised by the sim; zero = stop).
- Per tick, entities move in ascending `ObjectId`, X then Y then Z. Each axis move
  is swept: the box extended by the move is tested against other `Solid` boxes and
  the move is cut at the first contact, so fast movers (up to `MAX_SPEED` =
  1000 u/s) neither tunnel through thin walls nor stall short of them (review
  finding D1). Boxes already overlapping when authored are ignored so they can
  separate. Overlap is strict 3D:
  boxes whose gap or penetration is within `CONTACT_EPSILON = 1e-4` do not
  collide, so a box on a bridge deck or under it is not blocked by a 2D
  footprint overlap. Entities stay inside world bounds.
- Seeded SplitMix64 RNG lives in the simulation. Same scene + seed + ticks →
  identical world state.

## 8. Character frame

`CharacterFrame::new(GridSize)`, `1 <= width,height <= 1024`.
`Cell { glyph, fg, bg, depth: f32, object: Option<ObjectId> }`. Exports (W1):
`to_text()` (glyph rows, `\n` after each row) and, with the `serde` feature,
`Serialize` for JSON (serde_json is used by omni-cli; core only derives). Empty
cells serialise `depth` as `null`.

## 9. Scene format v1 (omni-scene, W3)

Top-level JSON object; unknown fields rejected (`deny_unknown_fields`).

| Field | Type | Required | Meaning / limits |
|---|---|---|---|
| `schema` | string | yes | must be `"omni-scene"` |
| `version` | integer | yes | must be `1` |
| `name` | string | yes | ≤ 64 bytes, display only (core never branches on it) |
| `seed` | u64 | no (0) | simulation RNG seed |
| `world.min` / `world.max` | [f32;3] | yes | world bounds |
| `palette` | ["#rrggbb", …] | yes | 1..=256 colours |
| `materials[]` | object | yes | 1..=256, ids assigned in array order |
| `materials[].id` | string | yes | unique, ≤ 64 bytes |
| `materials[].top/side_x/side_y` | FaceStyle | yes | |
| `materials[].bottom` | FaceStyle | no (= top) | |
| FaceStyle | `{ "glyph": "#", "fg": 3, "bg": 0 }` | | glyph = exactly one printable ASCII char; fg/bg palette indices |
| `camera` | object | no | `target` [f32;3], `yaw_deg`, `pitch_deg`, `zoom`, `char_aspect`; each optional, defaults §4 |
| `frame` | object | no | `width` (160), `height` (90), `background` FaceStyle (`" "`,0,0) |
| `entities[]` | array | yes | ≤ 100 000; ObjectIds assigned in array order |
| `entities[].id` | string | yes | unique, ≤ 64 bytes; becomes `Entity.label` |
| `entities[].material` | string | yes | must name a material |
| `entities[].min` / `max` | [f32;3] | yes | box |
| `entities[].kind` | `"solid"`/`"decor"` | no (solid) | |
| `entities[].motion` | object | no (static) | `{"type":"linear","velocity":[..]}`, `{"type":"waypoints","points":[[..],..],"speed":s,"looped":true}`, `{"type":"controlled","speed":s}` |

Input text ≤ `MAX_SCENE_BYTES = 8 MiB` before parsing.
`load(&str) -> Result<SceneDesc, SceneError>` parses and checks schema/version;
`build_world(&SceneDesc) -> Result<World, SceneError>` resolves names and calls
the validating core API. `SceneDesc::camera_desc()` / `frame_size()` /
`background()` give the front-ends their start view.

Scenes (W3): `assets/scenes/spatial-test.json`, `assets/scenes/courtyard.json`,
and `assets/scenes/bench-1000.json` generated by a seeded generator committed
with it (`assets/scenes/gen/`), ≈1 000 simple entities, for A9.

## 10. Crates and dependencies

| Crate | Depends on | Role |
|---|---|---|
| omni-core | glam, thiserror, serde (optional feature `serde`) | world, camera, simulation, collision, render, frame |
| omni-scene | omni-core, serde, serde_json, thiserror | schema v1, validation, loading |
| omni-desktop | omni-core, omni-scene, winit, softbuffer, fontdue, png | window, input, glyph cache, presentation, `--dump-png` |
| omni-cli | omni-core (serde), omni-scene, serde_json | headless export, regression, bench |

Versions are locked in `Cargo.lock`; workers build with `--locked`.

## 11. Performance plan

Target in `tech.md`. The hot loop is covered cells per entity. Measure first
(omni-cli `bench`, release), timing simulation, character generation and glyph
presentation separately. Only then consider caching by `World::revision()`, row
parallelism or SIMD. No threads in the reference path.

## 12. Determinism and tolerances

- `HIT_EPSILON = 1e-5`, `DEPTH_EPSILON = 1e-4`, `CONTACT_EPSILON = 1e-4`
  (world units). Depth tie → lower `ObjectId`; same object → face priority.
- No HashMap/HashSet iteration in sim, render or scene→world paths; entity and
  material order = array order.
- Integer ticks, constant `FIXED_DT`; render reads no clock.
- f32 + glam on one machine is deterministic run to run; cross-platform
  bit-identity is not claimed.
- Golden frames are produced by the integrator after integration (P2).

## 13. Ownership and process

See the P0 handover (`.local/handover/p0.md`, not committed) for the file
ownership table, test prefixes, change protocol and commit-slot plan. Summary:
integrator owns `lib.rs`, `types.rs`, `error.rs`, every `Cargo.toml`,
`Cargo.lock`, `tests/api_shape.rs`, `examples/`, docs and reports; W1 owns
camera/render/frame/material + `tests/render_*` + `fixtures/render/`; W2 owns
world/simulation/collision + `tests/sim_*` + `fixtures/sim/`; W3 owns
omni-scene internals + `assets/scenes/`; W4 owns omni-desktop/omni-cli
internals + `assets/fonts/`.
