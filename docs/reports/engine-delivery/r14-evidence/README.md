# R14 evidence — Case B replay, core7 + content10 merged, demo-vq-8

Integrator chat-17, 2026-12-04 13:23–14:50 UTC, macOS 26.6 arm64 (Apple M2 Pro),
rustc 1.95.0, Apple clang 21.0.0, Python 3.9.6 (`/usr/bin/python3`) for the replay and
parity runs. Performance NOT MEASURED.

## Commits on main
| Commit | What |
|---|---|
| 3c12bcc | cross-language replay of a pose-target script (Rust test, C++ example, Python example, `replay3.sh`) |
| 59bd0fc, 725280b, 14b2484, 8326e9f | core7 (cherry-picks of 0f1354b, cff7505, 978cdce, 29561f4): all lights per hit, mounted light skips its parent in shadow tests |
| fd47f6a | content10 (16e1568): Case B drive scene, follow controller, evidence |
| 61b1991 | `[[example]] case_b_follow` in `crates/omni-scene/Cargo.toml` |
| ee41f6f | light-cut gate closed (ADR 0007, design amendments, review status) |

## Checks (`checks-merged.txt`, at 8326e9f + content10)
fmt OK, clippy `-D warnings` OK, 280 passed, 0 failed, 1 ignored, release build OK,
Python 41 tests OK, v1 courtyard PNG byte-identical.

## Three-language Case B replay (`replay/`)
Script: `case_b_follow assets/scenes/case-b-drive.json 1200 <targets>` on merged main
reproduces content10's committed `case-b/case-b-drive.targets.txt` byte for byte
(sha256 35d45d4e…6ec5f). Command per scene:
`bindings/python/replay3.sh assets/scenes/<scene>.json <targets> <out> 60 /usr/bin/python3`
(frozen `@rpath` library copy, `CARGO_TARGET_DIR=.local/integ/n4-target`).

| Scene | Result | Lamp move / errors / release |
|---|---|---|
| case-b-drive | all 69 files identical in Rust, C++ and Python (size, glyph, fg, bg, object, depth every 60 steps, 1200 steps) | static lamp move changes 76746 cells; mounted-light move, pose target on a static object, unknown object and use after release/close all give the same error in each language; error calls change 0 cells |
| case-b-drive-lamps-off | all 69 files identical | lamp move 77254 cells; same errors |

Frozen library sha256 57c1727a…e733 (identifies this build dir, not the commit).

## Parity rerun (`bindings-61b1991/run.txt`)
`parity-all.sh` at 61b1991, 14:00–14:29 UTC: all identical in 11 runs (six default
scenes, three `--light` runs, case-b-static, case-b-drive; 21 files each, spatial-test 15).
C++ `build.sh` 14470 checks, 0 failures in every run (13 builds incl. the replays).

## Case B rerendered on merged main (`../case-b/r14-merged/`, `r14-merged-compare/`)
content10's frames in `case-b/b2`, `b3`, `b4`, `b6` were rendered before core7.
Rerendered with `case_b_follow --replay … --frames` and `case-b/tools/ocf_raster.py`.
- B4 stats from the merged-main run equal content10's `case-b/b4/b4-stats.txt` (diff empty).
- Lamps-off frames f00420 and f00960: byte-identical PNGs to the pre-core7 ones.
- Lamps-on frames: 25506 (f00420) and 15991 (f00960) of 6635520 pixels differ, max
  channel delta 141 / 167 (`cmp.py`). Crops (left pre-core7, right merged):
  `crop-drive-f00420.png`, `crop-drive-f00960.png`. By eye the two are hard to tell apart
  at full frame; the change sits in the beam pools and the cars' own lit faces.
- Lamps on vs off, merged main (`onoff.py`): changed cells 4636 / 4901 / 4510 / 5073 / 2463
  of 92160 at steps 0 / 420 / 600 / 960 / 1200 (content10 pre-core7: 4573 / 4644 / 4471 /
  4934 / 2329). Cells with fg ≥ 30 brighter: 1707 / 2375 / 2407 / 2832 / 1423.
- Opened: `r14-merged/drive-f00420.png` against `b3/lamps-on-f00420.png`, the f00420
  crop. Both cars, both beam pools on the road and the crates' lit face are present in each.

## Named views against demo-vq-7 (`out/`, `luma-r12-vs-r14.txt`)
`python3 assets/scenes/views/render.py assets/scenes/views/<scene>.views.json <out>/views-<scene> 121`
at ee41f6f (same views and settings as `r12-evidence/out/`). Per-view JSON moved to
`.local/integ/r14-views-json/` (not committed).

| View | Median luma demo-vq-7 → now | Opened | Seen |
|---|---|---|---|
| hill-corner full | 11.6 → 17.9 | yes, beside R12's | brighter square and walls; both figures readable with shaped coats and faces; roofs lower; lower dark area smaller |
| lantern-lane full | 14.1 → 18.4 | yes | lit gable with window groups, three lamp posts with lit glass, walker in the red coat on the path; the roof is still a large blue field |
| other views (houses, lamplighter, square; character, house, lamp-door, terrace) | +5 to +12 each | no | numbers only |

`out/desktop-case-b-drive-f120.png`: `omni-desktop assets/scenes/case-b-drive.json
--dump-png … --after-frames 120`. The desktop has no pose-target driver, so both cars
stand at their start poses with the headlamp pool on the road; the drive itself is only
in the replay and the `case_b_follow` frames.
