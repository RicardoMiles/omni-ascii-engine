# Omni ASCII Engine

A small, native-ASCII game engine prototype in Rust. The world is real 3D state
(right-handed, Z up, axis-aligned boxes). For every character cell the core casts
one orthographic ray, finds the nearest box in 3D and picks a glyph and colours
from that box's material. The result is a `CharacterFrame` that a window or the
command line shows. No 3D pixel image is ever made and then turned into ASCII.

Status: **prototype**. It has a fixed oblique camera with pan, zoom and reset, two
data-driven scenes plus a 1 000-box benchmark scene, simple motion and 3D box
collision, a desktop viewer and a headless CLI. It was verified on one macOS machine
only. See [Limits](#prototype-status-and-limits).

## Build

Needs Rust 1.95.0. `rust-toolchain.toml` selects it through rustup.

```
cargo build --workspace --release --locked
```

Checks used for every commit:

```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
```

## Run

Scenes live in `assets/scenes/`: `spatial-test.json` (bridge, stacked and
intersecting boxes), `courtyard.json` (an original small courtyard) and
`bench-1000.json` (1 000 boxes for the benchmark).

Desktop window:

```
./target/release/omni-desktop assets/scenes/spatial-test.json
./target/release/omni-desktop assets/scenes/courtyard.json
```

| Key | Action |
|---|---|
| Arrows / WASD | pan |
| `+` / `-` / mouse wheel | zoom |
| R | reset the camera |
| I J K L | move the controlled entity on the ground (forward, left, back, right) |
| O / U | move the controlled entity up / down |
| Esc | quit |

Scripted run with dumps of exactly the presented pixels (no screen-recording
permission needed):

```
./target/release/omni-desktop assets/scenes/courtyard.json \
  --input-script "wait 5; dump home.png; pan 12,0; dump pan.png; zoom 2; dump zoom.png; reset; dump reset.png; quit"
```

Headless frame (text or JSON with glyph, colours, depth and object id per cell):

```
./target/release/omni-cli render assets/scenes/courtyard.json --steps 60 --format text
./target/release/omni-cli render assets/scenes/courtyard.json --steps 120 --move 1,0,0   # drive controlled entities
./target/release/omni-cli render assets/scenes/spatial-test.json --format json --out frame.json --grid 80x45
```

Benchmark (100 warm-up + 1 000 timed frames; JSON report):

```
./target/release/omni-cli bench assets/scenes/bench-1000.json --grid 160x90 --samples core.json
./target/release/omni-desktop assets/scenes/bench-1000.json --bench --samples desktop.json
```

Golden frames for regression live in `crates/omni-scene/tests/golden/`; the `-t120`
ones drive controlled entities with `--move 1,0,0` (same as the test).

Library example:

```
cargo run -p omni-scene --example render_scene -- assets/scenes/courtyard.json 60
```

## Layout

| Path | Role |
|---|---|
| `crates/omni-core` | world, camera, simulation, collision, per-cell render, `CharacterFrame`; no I/O, no window |
| `crates/omni-scene` | versioned JSON scene format v1, validation, loading into a `World` |
| `crates/omni-desktop` | winit window, fontdue glyph tiles, softbuffer presentation, input |
| `crates/omni-cli` | headless render, JSON/text export, benchmark |
| `examples/` | public API example |
| `assets/` | scenes, font and its licence |
| `.kiro/specs/native-character-prototype/design.md` | algorithms, formats, tolerances |
| `docs/adr/` | architecture decisions |
| `docs/reports/` | acceptance, performance, execution log, screenshots |

## C++ / Python access

Implemented. Both bindings call the same Rust simulation and character-rendering
core through the `omni-ffi` C ABI; neither contains a separate renderer.

- [C / C++](bindings/cpp/README.md): a C header and C++17 RAII wrapper with
  scene loading, simulation, camera and lighting controls, frame access, error
  handling, and runnable examples.
- [Python](bindings/python/README.md): the `omni_ascii` package uses `ctypes`
  over the same shared library, with an `Engine` context manager and exceptions.
  PyO3 was an early proposal; it is not the implemented binding.
- [ADR 0006](docs/adr/0006-c-abi-facade-v1.md) describes the implemented
  single-handle ABI, ownership, status codes and panic containment. It supersedes
  the historical proposal in [ADR 0004](docs/adr/0004-ffi-boundary.md).

The [demo-vq-9 validation record](docs/reports/engine-delivery/release-demo-vq-9.md)
includes 41 passing Python tests and matching Rust/C++/Python outputs for the
moving vehicle replay (69 files) and hill-corner scene (21 files). The final
lantern-lane parity and lamps-off replay checks were not completed before the
freeze. Bindings were verified on macOS arm64; other platforms and C++ static
linking remain unverified. These are usable source bindings, not published
registry packages or cross-platform binary distributions.

## Prototype status and limits

- Verified on macOS 26.6, Apple M2 Pro, only. Windows, Linux and low-end machines are not verified.
- The camera angle is fixed (yaw 45°, pitch ≈35.3°); free rotation is a later phase,
  though the camera basis is already derived from yaw/pitch.
- The world is axis-aligned boxes only. Lighting is per-face material styles. There are no meshes, slopes, audio, networking or editor.
- Collision is a per-axis swept 3D box test that stops movers at contact, not a physics
  engine (no push-out, no friction). Speeds are capped at 1000 units/s.
- Render cost grows with the cells each box's projection covers. The 1 000-box benchmark
  is at about 1 ms or less per frame at any zoom, but 1 000 large boxes stacked over the same
  cells take about 120 ms. One frame is capped at 20 M ray tests (`MAX_RAY_TESTS`). Past
  that, `omni-cli render` fails with an error and the desktop warns and skips later boxes.
  See [performance](docs/reports/performance.md).
- The fixed camera always looks down, so `bottom` face styles are never visible yet.
- A zero-volume world box is accepted and simply renders nothing.
- Real keyboard and mouse input has not been tested by a person. Pan, zoom and reset are
  shown through `--input-script` dumps.
- Remote `main` on GitHub has to be published by the owner (the agent's policy
  blocks it); the same history is on the `integration` branch.
- Engine code, original examples and original scene/model assets are licensed under [Apache-2.0](LICENSE), allowing commercial use, including closed-source games, subject to its terms. Third-party components retain their own licences: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Results: [acceptance](docs/reports/acceptance.md), [performance](docs/reports/performance.md).

## Project documents

- Product: [product.md](.kiro/steering/product.md) · Tech: [tech.md](.kiro/steering/tech.md) · Structure: [structure.md](.kiro/steering/structure.md)
- Execution rules: [AGENTS.md](AGENTS.md) · Requirements: [requirements.md](.kiro/specs/native-character-prototype/requirements.md) · Tasks: [tasks.md](.kiro/specs/native-character-prototype/tasks.md)
