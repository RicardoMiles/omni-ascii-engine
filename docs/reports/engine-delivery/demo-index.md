# Demo index (D6)

## demo-vq-1 — first improved visual build
- Tag: `demo-vq-1` (annotated, non-moving; never move or overwrite).
- Commit: `3c983847cc32c1eaa139057490f38836befee8f9` (main, 2026-12-03 21:53:35 UTC
  author time). Tagged 2026-12-03 21:56 UTC by integrator chat-17. Not pushed
  (Crew blocks push to main); remote state unchanged.
- Platform actually run: macOS 26.6, arm64 (Apple M-series), rustc 1.95.0,
  Python 3.12.8, Apple clang (see `ffi-cpp/environment.txt`).
- Contents: R2a/R2b visual core (composite primitives with carve, posed
  rig, point light + shadows, procedural materials), original v2 asset
  libraries `assets/models/*.json`, layouts `assets/scenes/lantern-lane*.json`
  and `assets/scenes/hill-corner.json`, desktop window fit/letterbox, C ABI v1
  with C++ RAII wrapper and Python ctypes package.

## Run
```sh
git checkout demo-vq-1
cargo build --workspace --release --locked
./target/release/omni-desktop assets/scenes/lantern-lane.json      # window; arrows/WASD pan, +/- zoom, R reset, IJKL move, Esc quit
./target/release/omni-desktop assets/scenes/hill-corner.json       # second layout, same assets
cargo run --release -p omni-core --example visual_probes -- <out-dir>   # Rust-API probes
bindings/cpp/build.sh                                               # C/C++ build + tests
PYTHONPATH=bindings/python python3 -m unittest discover -s bindings/python/tests
PYTHONPATH=bindings/python bindings/python/parity3.sh assets/scenes/lantern-lane.json <out-dir> 60
scripts/bundle-macos.sh                                             # macOS .app (display worker)
```

## Media / evidence (all from this build unless noted)
| What | Path | Command |
|---|---|---|
| lantern-lane, default camera, frame 120 | `demo-vq-1/lantern-lane.png` | `omni-desktop assets/scenes/lantern-lane.json --dump-png <p> --after-frames 120` |
| lantern-lane lamp off, same camera/frame | `demo-vq-1/lantern-lane-lamp-off.png` | same, `lantern-lane-lamp-off.json` |
| hill-corner (second layout), frame 120 | `demo-vq-1/hill-corner.png` | same, `hill-corner.json` |
| Rust/C++/Python per-cell parity on lantern-lane (move, lamp off/on, pan, zoom, reset) | `demo-vq-1/parity3-lantern-lane.log`, `demo-vq-1/parity3-lantern-lane-effects.txt` | `parity3.sh assets/scenes/lantern-lane.json <out> 60` → "all 21 files identical"; lamp toggle changes 662 cells |
| Visual probes (assets, material close-up, lamp on/off/blocked, self-shadow) | `../visual-quality-prototype/probes/` | `visual_probes` example (worker run at 3f19cc4, same core code) |
| V6 window fit, dense 10 s sequences (old courtyard scene, display worker) | `../visual-quality-prototype/evidence/v6/` | see notes.md there |
| Python binding evidence | `python/` | `bindings/python/run_evidence.sh` |
| C++ binding evidence | `ffi-cpp/` | `bindings/cpp/build.sh`, `parity.sh` |

Frames dumped with `--dump-png` are the desktop's presented glyph pixels of the
CharacterFrame (3360x1904 px, cell 14x28, scale 2); no retouching.

## What the integrator saw (viewed 21:55 UTC, default camera only)
- Both layouts render as dense character fields with no cropping; the cold
  dark ground and warm `@` window/door clusters are visible; roof slopes read
  as `-`/`=` courses; vegetation shows as green `*&%` patches.
- The whole frame is very dark at the default camera: most surfaces sit at
  the bottom of their glyph ramps and the warm light spill on walls/ground is
  faint. The walking character is not distinguishable at this zoom.
- Lamp off vs on differs in 662 cells (parity effects), but the difference is
  hard to see in the full-frame PNG.
- Window launched for real with a scripted pan/zoom/reset (`--input-script`),
  exit 0; real keyboard/mouse in this build NOT verified by the integrator.

## Status
F2 NOT PASSED: no reference comparison on this build yet; brightness,
light spill and character readability are the visible gaps. Close-ups of
assets/character and >= 10 s continuous evidence of this build are still
owed. Performance NOT MEASURED. F4/F5/F6: bindings real and parity identical
on spatial-test, the lantern fixture and lantern-lane; final acceptance per
`binding-review-plan.md` still to be judged by the supervisor.
