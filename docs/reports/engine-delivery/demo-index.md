# Demo index (D6)

## demo-vq-1 — first improved visual build
- Tag: `demo-vq-1` (annotated, non-moving; never move or overwrite).
- Commit: `3c983847cc32c1eaa139057490f38836befee8f9` (main, 2026-12-03 21:53:35 UTC
  author time). Tagged 2026-12-03 21:56 UTC by integrator chat-17. On origin since 22:46:20Z as a tag
  (see `remote-status.md`); origin `main` itself is still 52da712.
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

## demo-vq-2 — R3 repaired visual build
- Tag: `demo-vq-2` (annotated, non-moving) → `65a8108ab99a2ff6728482c1c427307f024d4dbb`
  (author time 2026-12-03 22:27:27 UTC). Tagged 2026-12-03T22:30:58Z (tagger date) after viewing lantern-lane
  frame 120 (clearly better than demo-vq-1: cold dark ground, warm windows and lamp
  pools, readable walker). `demo-vq-1` unchanged. On origin since 22:46:20Z (see `remote-status.md`).
- Adds over demo-vq-1: core gap repair 9e7e242 (bulb shadows, tone curve, warm fg/bg
  spill, calmer ground), content tuning 157fdae + 65a8108 (darker, colder lighting,
  default cameras on the walker loop), final binding evidence 62185cf.
- Run: same commands as demo-vq-1 with `git checkout demo-vq-2`.
- Media: `r3-evidence/README.md` (full views, lamp on/off/blocked, asset and character
  close-ups, 720-frame and 180-frame every-frame sequences with mp4 + contact sheets,
  binding parity on this exact build).
- Status: F2 UNVERIFIED (no reference comparison of this build yet). See `acceptance.md`.

## demo-vq-3 — R5 build (core3 + content2)
- Tag: `demo-vq-3` (annotated, non-moving; tag object 41c28d2) → `e1c13b9ff82e8f9aff0b80e10af5ff9c1ea9c024`
  (author time 2026-12-04 00:28:15 UTC). Tagged 2026-12-04T01:07:55Z (tagger date) after
  viewing the R5 full views and close-ups next to demo-vq-2's. Clearly better than demo-vq-2:
  lantern-lane shows the whole house uncropped (demo-vq-2 cut it), the moon rim on the roof,
  terrace rail and planters; the `@` walls, plants and lamp of demo-vq-2 are gone; the walker
  close-up reads as hat, red coat, staff, legs and a warm lantern. `demo-vq-1` and `demo-vq-2`
  unchanged.
- Adds over demo-vq-2: R4 fixes 470ead6 (bindings load the build under test), core3 7bc4a2f
  (bounded coverage samples, band-limited object texture) + eb29cea (probe evidence),
  content2 e1c13b9 (recomposed lantern-lane, readable rig with lantern, glyph families without
  `@`, named close-up views, moved hill-corner pines, controlled lamplighter).
- Run: same commands as demo-vq-1 with `git checkout demo-vq-3`. Named close-ups:
  `assets/scenes/views/*.views.json` with `assets/scenes/views/render.py`.
- Media: `r5-evidence/README.md` (full views, lamp variants, named-view close-ups, 720-frame
  every-frame sequence with one camera step per frame, consecutive-frame tiles, parity on
  this exact build including set_input on the hill-corner lamplighter).
- Status: F2 UNVERIFIED (no reference comparison of this build by the supervisor).
  Performance NOT MEASURED. See `acceptance.md`.

## demo-vq-4 — R7 build (content3 + core4)
- Tag: `demo-vq-4` (annotated, non-moving; tag object 525f57d) → `19ad5f62c48ff6b4cdd313467f805d759b7a5983`
  (author time 2026-12-04 02:31:24 UTC). Tagged 2026-12-04T03:09:53Z (tagger date) after viewing
  the R7 full view, close-ups and pan-y/zoom tiles. Clearly better than demo-vq-3: ground fills
  the frame with no black margins, slate roof rows with eave and dormer, arched window surrounds,
  path curbs, and hats with pale rims instead of black discs. demo-vq-1..3 unchanged.
- Adds over demo-vq-3: content3 e2489f1, core4 83789f0 (steady thin-part width, whole-cell figure
  steps, exact vertical pan) + 19ad5f6 (probe evidence).
- Run: same commands as demo-vq-1 with `git checkout demo-vq-4`.
- Media: `r7-evidence/README.md`.
- Status: F2 UNVERIFIED. Performance NOT MEASURED. See `acceptance.md`.

## demo-vq-5 — R9 build (content4 + core5)
- Tag: `demo-vq-5` (annotated, non-moving; tag object 8f7040e) → `16fd8c926193baa48b320f835a2d66a49fb460c9`
  (author time 2026-12-04 04:25:34 UTC). Tagged 2026-12-04T05:09:33Z (tagger date) after viewing
  both full stills, all nine named views and all six consecutive tiles. Clearly better than
  demo-vq-4: the hill-corner houses stand apart (R7 showed one roof mass), smaller brims with lit
  faces, dormers and chimney glow on the lantern-lane house, lamp pools on the path, pan residue
  equal or lower and no thin-post flip seen on pan y. demo-vq-1..4 unchanged.
- Adds over demo-vq-4: content4 ec95aab, core5 74a202f (shadow and body light follow the snapped
  figure; view-facing normal on thin bars) + 16fd8c9 (probe evidence).
- Run: same commands as demo-vq-1 with `git checkout demo-vq-5`.
- Media: `r9-evidence/README.md`.
- Status: F2 UNVERIFIED. Performance NOT MEASURED. See `acceptance.md`.

## demo-vq-6 — R11 build (R10 fixes + content5)
- Tag: `demo-vq-6` (annotated, non-moving; tag object c9dead7) → `c00234cfb772bc277248053c54ea89dfe6324f5c`
  (author time 2026-12-04 06:51:17 UTC). Tagged 2026-12-04T07:52:08Z (tagger date) after viewing
  both full stills, all nine named views and all six consecutive tiles. Clearly better than
  demo-vq-5: larger figures in hill-corner with the second house turned 45° (no eave at the frame
  edge), the walker's staff beside the coat instead of through it, the dark empty areas in
  lantern-lane filled by pines, trees, dormers and props, warm lantern flames, and pan residue
  medians lower (pan x 31, pan y 25.5; demo-vq-5: 35, 36). demo-vq-1..5 unchanged.
- Adds over demo-vq-5: 9686cf1 (`--light <index|id>` for the binding parity scripts, lamp-off
  test asserts), content5 45148df as c00234c (assets only).
- Run: same commands as demo-vq-1 with `git checkout demo-vq-6`.
- Media: `r11-evidence/README.md`.
- Status: F2 UNVERIFIED. Performance NOT MEASURED. See `acceptance.md`.

## demo-vq-7 — R12 build (bindings fix + display2 + content6 + content8 + core6)
- Tag: `demo-vq-7` (annotated, non-moving; tag object 33c4786) → `77dbb2c95a48aaf45e75bb532297196b8d7e67ec`.
  Tagged 2026-12-04T10:56:13Z after viewing lantern-lane `full` and `character` and hill-corner `full`.
  Better than demo-vq-6 on coat form/material and the hill-corner side wall; roofs smaller but still
  larger than the walls (1.26 lane, 1.48 house-b, R13-1); much darker (median luma −15.4 / −19.8, R13-3);
  frame and an empty dark lower area in hill-corner. demo-vq-1..6 unchanged; demo-vq-6 is the fallback.
- Adds over demo-vq-6: Python 3.9 example fix and frozen-library parity (fc78ebe), display2 (per-build
  bundle id, idle main thread), content6, content8 (incl. Case B static draft), core6 (form shading,
  object-frame marks, 32 lights).
- Run: same commands as demo-vq-1 with `git checkout demo-vq-7`; macOS app:
  `scripts/bundle-macos.sh assets/scenes/hill-corner.json` → `target/macos/Omni hill-corner 77dbb2c.app`.
- Media: `r12-evidence/README.md`.
- Status: F2 FAIL (R13 review); real input UNVERIFIED. Performance NOT MEASURED.

## demo-vq-8 — R14 build (core7 + content10 + Case B replay)
- Tag: `demo-vq-8` (annotated, non-moving) → `ee41f6f82992cb000032045d6a61a602731219fe`.
  Tagged after viewing hill-corner `full` beside demo-vq-7's and lantern-lane `full`. Better than
  demo-vq-7 on brightness (median luma hill-corner full 11.6 → 17.9, lantern-lane full 14.1 → 18.4,
  other views +5 to +12) and hill-corner figure readability; more than 8 lights now add up without
  pops (core7). The lantern-lane roof is still a large field. demo-vq-1..7 unchanged; demo-vq-7 is the fallback.
- Adds over demo-vq-7: content9 (brighter scenes, smaller roofs, 12 lights), Case B freeze (ADR 0007:
  driven poses, yaw, mounted spot lights, ABI r1), core7 (all lights per hit, mounted light skips its
  parent), content10 (case-b-drive scenes, `case_b_follow` controller), C++/Python pose-target replay.
- Run: same commands as demo-vq-1 with `git checkout demo-vq-8`; Case B drive:
  `cargo run --release -p omni-scene --example case_b_follow -- assets/scenes/case-b-drive.json 1200 <targets>`;
  replay `bindings/python/replay3.sh assets/scenes/case-b-drive.json <targets> <out> 60`.
  macOS apps: `scripts/bundle-macos.sh assets/scenes/hill-corner.json` → `target/macos/Omni hill-corner ee41f6f.app`,
  same with `case-b-drive.json` (cars stand still in the desktop; no pose driver there).
- Media: `r14-evidence/README.md`, `case-b/drive.md`, `case-b/r14-merged/`.
- Status: F2 FAIL (no reference comparison); real input UNVERIFIED on this build. Performance NOT MEASURED.
