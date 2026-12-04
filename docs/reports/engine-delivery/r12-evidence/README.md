# R12 evidence — morning review into acceptance, Python 3.9 fix, frozen-library parity, integration to 77dbb2c

Integrator chat-17 (claude-opus-5.5), 2026-12-04 08:12–11:00 UTC (real times, `date -u`).
Platform: macOS arm64, Apple M2 Pro, rustc 1.95.0, Apple clang, CPython 3.9.6
(`/usr/bin/python3`) and 3.12.8 (`python3.12`). Performance NOT MEASURED.

## What changed

| Commit | What |
|---|---|
| 42f1eba | supervisor morning review `morning-2026-12-04/` committed as written; its `*.log` files force-added (the repo ignores `*.log`; the README cites them) |
| 5e90c4e | supervisor's coordination docs (AGENTS.md, steering, specs README, engine-delivery requirements/design/tasks, `case-b-vehicle-follow.md`, visual-quality requirements, ROADMAP), committed after the handover |
| fc78ebe | bindings: Python 3.9 example fix, `tests/test_example.py`, frozen library in `build.sh` / `parity3.sh` / `run_evidence.sh`, READMEs |
| a3b1b3f, 242f833, 39eec66 | display2 (1383cf7): per-build bundle id, idle main thread between slow frames, `r12-display/README.md` |
| fd8cc59 | content6 (2b1359d): figure form, strand coat material, graded slate, lower roof share |
| af5aead, cd76aa5 | content8 (d80523f, 2ea5368): Case B vehicles and static scene; house side wall broken up, wider house gap, Case B gravel. Its merge commit 889a193 (content6) was not replayed: content6 was already on main, and after af5aead the `assets/` and `case-b/` trees equal 889a193 |
| 0101a8c, 77dbb2c | core6 (977dde7, b30b8dc): form shading, depth-break outlines, orientation marks in the object frame (rest-pose point and normal), 32 lights with the 8 strongest per hit; `probes/r12/` |
| this commit | `acceptance.md`, `visual-gap.md`, `r12-review.md` (copy of the R12 review), `r12-display/README.md` follow-up, `tasks.md` N1/N2, execution log, this directory |

### Python 3.9 (R12-2, R12-7)
- `bindings/python/examples/run_scene.py:97` used `Path.write_text(..., newline="")`, which exists only from 3.10; `pyproject.toml` says `requires-python = ">=3.9"`. It now uses `open(path, "w", encoding="utf-8", newline="")`.
- `bindings/python/tests/test_example.py` runs `run_scene.py` as a script under the interpreter that runs the tests (`sys.executable`), on lantern-lane with `--light lamp-door`, and checks exit 0, `run.json` (Python version, `after_error_equals_reset`), every frame's `.txt` (no `\r`) and `.cells`, lamp-on = moved, lamp-off ≠ lamp-on.

| Run | Result | File |
|---|---|---|
| `test_example.py` on 3.9.6 with the old `run_scene.py` | FAILED, `TypeError: write_text() got an unexpected keyword argument 'newline'` | `python39-test-before-fix.txt` |
| full suite on 3.9.6 after the fix | 35 tests OK | `python39-tests.txt` |
| full suite on 3.12.8 after the fix | 35 tests OK | `python312-tests.txt` |

### Frozen library (morning dyld abort, R12-3)
- Cause: cargo gives `libomni_ffi.dylib` the install name `<target>/release/deps/libomni_ffi.dylib`, so the C++ programs loaded that absolute path and their rpath was unused. A release rebuild replaces `deps/` (`morning-2026-12-04/parallel-dylib-failure.log`).
- `bindings/cpp/build.sh` now copies the library to `$OMNI_FROZEN_LIB_DIR` (default `<target>/cpp/lib`), sets its id to `@rpath/libomni_ffi.dylib` with `install_name_tool -id`, re-signs it ad hoc, and links `scene_example`, `test_omni`, `c_smoke` with `-L` and `-rpath` to the copy. It prints the copy's sha256.
- `bindings/python/parity3.sh` gives each run its own `<out>/lib` (via `OMNI_FROZEN_LIB_DIR`) and sets `OMNI_FFI_LIB` to that copy, so C++ and Python load the same bytes. `parity3-result.txt` now has a `library <path> sha256 <hash>` line.
- `bindings/python/run_evidence.sh` freezes the library (through `build.sh`) and copies `omni-cli` before its runs. Shell syntax checked; not run end to end, because it rewrites the committed `docs/reports/engine-delivery/python/`.
- Check: `otool -D` on the copy and `otool -L target/cpp/test_omni` show `@rpath/libomni_ffi.dylib`.
- Check with the target library gone: `frozen-lib-removed-target.txt` (08:22:49–08:25:45Z). `build.sh` froze the library, then both `target/release/libomni_ffi.dylib` and `target/release/deps/libomni_ffi.dylib` were moved away; `test_omni` (14460 checks, 0 failures), `parity.sh --light lamp-door` (all frames identical) and the Python example on 3.9.6 (21 files equal to Rust) still ran. The libraries were rebuilt afterwards with `cargo build --release -p omni-ffi`.
- Still: run one build at a time. The evidence renderer `assets/scenes/views/render.py` (content's file) still calls `target/release/omni-cli` and `omni-desktop` directly; no build ran during the R12 renders.

## Commands

```sh
.local/integ/merge.sh <sha>...                  # cherry-pick, then fmt, clippy, test, release, Python
.local/integ/checks.sh                          # the same checks, logged
.local/integ/parity-all.sh <out>                # bindings/python/parity3.sh on every scene below
bindings/python/parity3.sh [--light <index|id>] <scene.json> <out> 60 [python]
/usr/bin/python3 -m unittest discover -s bindings/python/tests      # 3.9.6
python3.12 -m unittest discover -s bindings/python/tests            # 3.12.8
scripts/bundle-macos.sh assets/scenes/hill-corner.json
python3 assets/scenes/views/render.py assets/scenes/views/<scene>.views.json docs/reports/engine-delivery/r12-evidence/out/views-<scene> 121
target/release/omni-desktop assets/scenes/case-b-static.json --dump-png docs/reports/engine-delivery/r12-evidence/out/full-case-b-static.png --after-frames 120
```

`parity-all.sh` runs (`.local/`, not committed): hill-corner, lantern-lane, -lamp-off,
-lamp-blocked, spatial-test, v2-uses fixture lantern; `--light lamp-door` on
lantern-lane and -lamp-blocked; `--light lamp-square` on hill-corner; and, from
cd76aa5, `case-b-static`.

## Results

| Build | Checks | Parity (frozen library) | Files |
|---|---|---|---|
| 42f1eba (bindings edits uncommitted, = fc78ebe) | fmt, clippy OK; 249 passed, 0 failed, 1 ignored; release OK; Python 35 OK | nine runs all identical, 08:31:42–08:53:42Z | not copied (same code as fc78ebe) |
| fd8cc59 (+ display2, content6) | fmt, clippy OK; **250** passed, 0 failed, 1 ignored; release OK; Python 35 OK; v1 PNG identical | nine runs all identical, 09:12:05–09:36:14Z; C++ 14460 checks each | `checks-fd8cc59.txt`, `bindings-fd8cc59/` |
| cd76aa5 (+ content8) | fmt, clippy OK; 250 passed, 0 failed, 1 ignored; release OK; Python OK; v1 PNG identical | nine runs + `case-b-static` all identical (21 files each, spatial-test 15), 09:52:13–10:20:44Z | `checks-cd76aa5.txt`, `bindings-cd76aa5/` |
| **77dbb2c** (+ core6) | fmt, clippy OK; **255** passed, 0 failed, 1 ignored; release OK; Python OK; v1 PNG identical | nine runs + `case-b-static` all identical (21 files each, spatial-test 15), 10:26:55–10:55:35Z; C++ 14460 checks each; frozen library sha256 `f6222d32…a86c` in all ten | `checks-77dbb2c.txt`, `bindings-77dbb2c/` |

The frozen library sha256 was `13f25d3e…f388` in every run on fd8cc59 and
cd76aa5 (asset-only changes); core6 changed it to `f6222d32…a86c` at 77dbb2c.
These hashes identify a build in this build dir, not a commit (R13-9): the R13
review built 77dbb2c elsewhere and got `5d6ca0ec…3ac5`, with identical frames.
The 32-light budget is not exercised: no shipped scene has more than 8 lights
(R13-8).
`case-b-static` has no controlled entity (`ids []`), so its "moved" stage
equals "start"; its lamp stage switches light 0 (`effects-case-b-static.txt`).

## Native app for the supervisor's attach test (N2)

| | |
|---|---|
| path | `/Users/puhonghan/Desktop/omni-ascii-engine/target/macos/Omni hill-corner 77dbb2c.app` |
| executable sha256 | `e9edfbe1cf0d2817db238200ce44d90f65635d7e4533d4d2f6615276f731bb17` (`Contents/MacOS/omni-desktop`, after ad-hoc signing) |
| bundle id | `dev.omni-ascii-engine.hill-corner.g77dbb2c` |
| main commit | `77dbb2c95a48aaf45e75bb532297196b8d7e67ec` |
| built | 10:26 UTC, `scripts/bundle-macos.sh assets/scenes/hill-corner.json`; `codesign --verify --deep` OK |

Real keyboard, wheel, resize, IJKL movement and Esc on this build: UNVERIFIED.
The supervisor's 09:15 UTC observations were on the pre-content6 candidate
bundle `Omni hill-corner c3e4f89.app` (`r12-display/README.md`, follow-up);
they are not a PASS for this build.

## Frames rendered on 77dbb2c (`out/`)

Rendered 10:27–10:37 UTC. Same named views and settings as R11 (grid 240×96 or
120×60 for character views; yaw 45°; the scenes now use pitch 30, content6).
Per-view JSON moved to `.local/integ/r12c-views-json/` (not committed).

| File | Opened | What it shows |
|---|---|---|
| `out/views-lantern-lane/full-f121.png` | yes, beside R11's | roof clearly smaller (lower pitch, `^` slate courses, no `A/v` field); gable and side walls larger with lit arched windows and courses; tree outlines; walker coat in red `)` strands with a cream hem instead of an `X` block; a little darker overall |
| `out/views-lantern-lane/character-f90.png` | yes | flared coat with fold columns, cream hem, rounded boots apart, round teal brim over pale face rows, warm lantern at the hand, staff at the side. Reads as a shaped coat; the figure is still darker than the lit path |
| `out/views-hill-corner/full-f121.png` | yes | the two houses well apart; the right house shows a timber wall with lit window groups instead of a flat `#`/`*` slab (R12-5); roofs lower than walls; both figures in shaped coats on the lit square. Regression: darker frame, lower ~30 % empty dark ground; the right roof reads as a flat dark-blue block |
| `out/views-lantern-lane/{house,lamp-door,terrace}`, `out/views-hill-corner/{houses,square,lamplighter}` | no | generated, not opened |
| `out/full-case-b-static.png` | no | generated, not opened |

Mp4/continuous sequences were not re-rendered in R12; the R11 sequence and the
supervisor's QuickTime playback stand for c00234c only.

## Verdict on the frames

Tagged **`demo-vq-7`** (annotated, tag object 33c4786, tagger 2026-12-04T10:56:13Z) →
77dbb2c. Better than demo-vq-6 on coat form and material (shaped `)` strand
coats, no `X` block) and the hill-corner side wall (R12-5); roofs are smaller
than before. Correction (R13 review, R13-1/R13-3): roofs are **not** smaller
than the walls: blue roof / other house cells 1.26 (lantern-lane) and 1.48
(hill-corner house-b), only house-a is below 1 (0.89); by eye the lantern-lane
roof is still the largest shape. Not better: the frame is much darker (median
fg luma −15.4 lantern-lane, −19.8 hill-corner; content6 alone was about −7,
core6's tone curve darkens further),
hill-corner has a large empty dark lower area, and figures are still darker
than the lit ground around them; animation is unchanged and core6 reports coat
churn 4.6 % → 5.3 %. F2 is FAIL for demo-vq-7 (R13-2). demo-vq-6
(c00234c) stays unchanged as the fallback.

## Not committed (reproducible)
`.local/integ/r12-bindings*/` (full parity dirs, `*.log`, frozen library
copies), `.local/integ/r12-gone/` (target-removed run), `.local/integ/r12-out-fd8cc59/`
(intermediate fd8cc59 views, superseded), `.local/integ/r12*-views-json/`,
`.local/integ/r12-bundle*.txt`.

Not checked: real OS input on the integrated build; reference comparison of
77dbb2c; mp4 or continuous motion on 77dbb2c; the unopened views; Linux,
Windows, other Python versions; `run_evidence.sh` end to end.
