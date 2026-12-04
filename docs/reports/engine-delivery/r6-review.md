# R6 independent review — engine-delivery acceptance at demo-vq-3 (e1c13b9)

Reviewer: kirocrew-worker chat-25 (claude-opus-5.5), read-only. I wrote none of this work.
Time: 2026-12-04 01:13–01:40 UTC (`date -u`). Platform: macOS arm64, same machine as the integrator, rustc 1.95.0.
Checkout: `git worktree add --detach .local/review/wt-r6 demo-vq-3` → e1c13b9 (tag object 41c28d2). Removed at the end.
Target dir: `CARGO_TARGET_DIR=.local/review/r6-target`. No benchmark, profiling, frame-rate or memory sampling was run.
Report under review: `docs/reports/engine-delivery/acceptance.md`, `visual-gap.md`, `r5-evidence/README.md`, `demo-index.md` as of main a23e941.
Reference: I did not view the reel. Reference statements below come only from the supervisor's notes in `visual-gap.md`.

## What I reproduced

| Check | Result | Evidence (under `.local/review/`) |
|---|---|---|
| `cargo fmt --all -- --check` | exit 0 | `r6-cargo.log` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 | rerun, `clippy=0` |
| `cargo test --workspace --locked` | **243 passed**, 0 failed, 1 ignored (timing bench only) | `r6-cargo.log` |
| `cargo build --workspace --release --locked` | exit 0 | `r6-cargo.log` |
| `bindings/cpp/build.sh` | exit 0, "14460 checks, 0 failures", C11 smoke OK | `r6-bind/cpp-build.log`, `r6-bind.log` |
| Python unittest, `OMNI_FFI_LIB` = my lib, `CARGO_TARGET_DIR` = my target | 33 run, OK, **0 skipped** | `r6-bind/py-tests.log` |
| `parity3.sh <scene> <out> 60` on lantern-lane, -lamp-off, -lamp-blocked, hill-corner, v2-uses fixture lantern, spatial-test | 21/21/21/21/21/15 files identical in Rust, C++, Python | `r6-bind/<scene>/parity3-result.txt` |
| My sha256 sets vs `r5-evidence/bindings-e1c13b9/parity3-*.txt` | identical for all six scenes | sorted-hash compare |
| `cargo run --release -p omni-scene --example render_scene -- assets/scenes/hill-corner.json` | runs, 22 visible objects | console |
| 720-frame lantern-lane sequence with the R5 script (`r6-script.txt`) | 720 PNG + 720 `.txt`; **720/720 text frames identical** to the integrator's `.local/integ/seq/dense-lantern-lane` | `r6-seq/`, `r6_seq.py` |
| `omni-cli render --format json` ticks 100–130, 240×96 | per-cell object ids; tick-100 glyphs match `r6-seq/frame_000100.txt` exactly | `r6-json/`, `r6_coat.py` |
| `omni-cli render` door lamp, zoom 30·1.005^k, k=0..12, tick 120 | thin-part width profile | `r6-zoom/` |
| `git ls-remote origin` at 01:31:12Z | see F8 | console |

Images I opened and looked at myself:
- `r5-evidence/out/full-lantern-lane.png`, `full-hill-corner.png`
- named views `views-lantern-lane/character-f90.png`, `lamp-door-f90.png`, `house-f121.png`, `terrace-f121.png`; `views-hill-corner/lamplighter-f121.png`, `square-f121.png` (the integrator had not opened `square`)
- a side-by-side crop of `lamp-on.png | lamp-blocked.png | lamp-off.png` (`r6-frames/lamp-on-blocked-off.png`, crop 900×700 at 700,900, unscaled). `lamp-on.png` is byte-identical to `full-lantern-lane.png`.
- tiles I made from my raw sequence frames (crop, nearest-neighbour scale, nothing else): `r6-frames/walk-101-106.png` (×3), `panx-270-275.png`, `pany-310-315.png`, `pany-315-320-ground-brightened.png` (eq brightness +0.25, contrast 1.6, to see dark glyphs), `zoomin-400-405.png`
- six frames decoded from the committed mp4: `r6-frames/mp4-zoom-360-365.png`. `ffprobe`: `dense-lantern-lane.mp4` 720 frames, 60 fps, 12.0 s; `dense-character-close.mp4` 180 frames, 3.0 s. I did not play the mp4s in a player.

## Per-frame change counts (r5 continuous sequence, my rerun, 240×96 = 23040 cells)

Phases from the script: 1–240 static, 241–300 `pan 1,0`, 301–330 `pan 0,1`, 331–420 `zoom 1.005`, 421–510 `zoom 0.995`, 511–540 hold, 541 reset. Full table: `r6-seq-diffs.tsv`.

| Phase | Frames | Changed glyphs vs previous (min / median / max) | After undoing the one-cell shift |
|---|---|---|---|
| static (walker) | 2–240 | 34 / 65 / 270 | — |
| pan x | 241–300 | 3381 / 3714 / 3892 | 45 / 65 / 94 (all at the walker) |
| pan y | 301–330 | 5904 / 6264 / 6433 | 76 / 152 / 225 (walker **plus ground**, see R6-3) |
| zoom in | 331–420 | 1401 / 1591 / 1893 | — |
| zoom out | 421–510 | 1392 / 1547 / 1700 | — |
| hold | 511–540 | 38 / 53 / 65 | — |
| reset | 541 | 20505 | — |

Static surfaces with a static camera (ticks 101–130, object ids from JSON): 3–12 static-object cells change per frame, and **0** of them lie more than 21 cells from the walker's box. These are its shadow and lantern light.

Walker (`wanderer`, object 29), ticks 101–130: median 258 cells; median 46.5 glyph changes per frame among cells it covers in both frames (18.5 %). Red-coat cells only (fg red-dominant in both frames): median 112 cells, **16.3 %** change per frame. R4 measured 27 % for the whole walker.

## R4 findings — fixed or open

| R4 finding | State at demo-vq-3 | Evidence |
|---|---|---|
| F7-1 High, no continuous camera motion | **Fixed.** Every frame 241–510 is a camera step; no frame batches commands (max change 6433, reset alone 20505). | `r6-seq-diffs.tsv`; `make_evidence.py` `_steps()` adds `wait 1` |
| F7-2 Medium, thin parts pop under zoom | **Partly fixed, still open** (R6-1). Bars no longer vanish or merge: the door-lamp cage keeps two `0000` panels at every step. The post now doubles in width, 2 → 4 cells, in one 0.5 % zoom step. | `r6-zoom/k0.txt`, `k1.txt`; `mp4-zoom-360-365.png` |
| F7-3 Medium, coat boils | **Reduced, still open** (R6-2). 16.3 % of coat cells per frame, down from 27 % (whole walker). | `r6_coat.py`, `walk-101-106.png` |
| F7-4 High, close-up row overstated | **Fixed.** The row is now UNVERIFIED (captured; integrator viewed) and lists unopened files. `lamp-door-f90.png` shows the warm pool on the path, the lit wall and the walker inside the pool. `house-f121.png` shows the whole house. | images above |
| F6-1 Medium, v2 "moved" not controlled | **Fixed.** hill-corner loads `controlled=[25]`. At tick 60, `omni-cli --move 1,0,0` vs no move differs in 486 cells. The Python `moved.txt` is byte-identical to the `--move` render. | `r6-bind/hill-corner/py-stdout.txt`, `r6-hc-*.txt` |
| F5-1 Low, wrong library / skipped test | **Fixed.** `parity3.sh` exports `OMNI_FFI_LIB` from `CARGO_TARGET_DIR`. `_native.py` and `test_parity.py` honour `CARGO_TARGET_DIR`. 0 skips. | `bindings/python/parity3.sh:20-26`, `py-tests.log` |
| F1-1 Low, stale `#[ignore]` | **Fixed.** The only `#[ignore]` left is the timing bench (`render_occlusion.rs:409`). | grep |
| F8-1 High, stale F8 label | **Fixed.** F8 is PASS. `demo-index.md` says the tags are on origin. | ls-remote below |

## Findings at demo-vq-3

Severity: **High** = a claim or status is wrong, or evidence does not show what it says. **Medium** = a real gap the report should state. **Low** = wording or reproducibility.

### R6-1 — Medium — thin parts still pop under slow zoom (now by widening)
- The core3 rule "a thin part hit by any sub-sample wins the cell" (`render.rs` `coverage_pass`) dilates thin parts. Their width moves in whole steps.
- Door lamp, tick 120, target 7.32,6.32,1.3, grid 120×60. Post width is 2 cells at zoom 30.0 and **4 cells at 30.15** (k0 → k1). The cage widens 14 → 16 cells at k5 (`r6-zoom/k*.json` row profiles).
- In the committed mp4, frames 360–365, the lamp-west post changes `II II` → `IIIII` → `III III`, and the lantern block changes outline frame to frame.
- No cage bar vanishes or merges any more.
- Fix: weight thin-part wins by sample count (for example, ≥ 2 of 16 samples), or round the drawn width. Add a test that a thin part's width changes by at most one cell per 1 % zoom.

### R6-2 — Medium — walker coat and lantern still change glyphs every frame
- Default camera, ticks 101–130: 16.3 % of red-coat cells change glyph per frame (median 18 of 112 cells). The whole walker is 18.5 %.
- In `walk-101-106.png`:
  - the coat's `x X +` mix reshuffles each frame
  - the hat cap changes `~s~~` → `ss` → `=x~`
  - the lantern's `0000` block changes outline (`0000` → `00|0` → `00I00`)
- Part of this is real sub-cell motion: the walker moves about 0.4 cell per frame. The lantern outline changes come from R6-1-style coverage switching.
- Fix: keep the open-gap note in F7/F2. Use limb-local texture coordinates for the coat. Treat the lantern as one solid part, not a thin part, so its outline is stable.

### R6-3 — Low — vertical pan makes dark ground sparkle; only horizontal pan is tested
- After undoing the one-row shift, pan y (frames 301–330) leaves 76–225 changed cells per frame. Pan x leaves 45–94, all at the walker.
- Tracking world-fixed cells over 30 frames:

  | Phase | Cells ≥ 100 columns from the walker that change | Of those, ≥ 3 changes |
  |---|---|---|
  | static | 0 | 0 |
  | pan x | 15 | 0 |
  | pan y | 156 | 130 |

  Glyphs flip `;`↔`:` on the ground and `,`↔`.` at the far ground edge (`r6_track.py`, `pany-315-320-ground-brightened.png`).
- These glyphs are near-black, so the sparkle is faint. The one-cell pan test `one_cell_pan_shifts_the_texture_by_exactly_one_cell` (`visual_lighting.rs:427`) covers only `dx = +1`.
- Fix: add the `dy = 1` case. Look at rounding in `Camera::pan` (`b.up * dy * char_aspect / zoom`) and at the ground texture lattice.

### R6-4 — Medium (F2) — character hats read as black holes
- `lamplighter-f121.png`: the top third of the view is a near-black disc, the hat. Its rim is almost lost against the dark ground.
- `square-f121.png`: both characters show large black blobs over the warm lamp pool. They read as holes, not hats.
- `character-f90.png` is better: the walker's brim catches some light.
- Fix: give the hat a lit rim or moon fill, so it separates from the background. This is the "bright form separation" the reference notes ask for.

### R6-5 — Low — stale numbers and wording in acceptance.md
- F1 says "`cargo test --workspace --locked` gives 236 passed". At e1c13b9 it is **243 passed, 1 ignored**.
- F4 "Build and test at 65a8108" and F5 "Tests at 65a8108" are not updated. The R5 reruns appear only under F6. They should be cited in F4 and F5 as the build judged.
- F6 says set_input on the lamplighter "changes 1875 cells". That count is start → moved, so it includes the waypoint walker. Movement by set_input alone is 486 cells (same tick, move vs no move).
- `r5-evidence/README.md` marks `lamp-on.png` "not opened". It is byte-identical to `full-lantern-lane.png`; say so.

### R6-6 — Low — evidence media
- Both mp4s are `yuv420p` crf 20. Chroma subsampling softens one-cell coloured glyphs, so the PNG frames remain the primary evidence.
- Neither the integrator nor I played the mp4s in a player. I decoded frames 360–365 and checked frame count and length.
- Fix: say "decoded frames viewed" in F7, and leave playback to the supervisor.

### F1 — confirmed PASS (re-check of the colour-framebuffer and scene-name rules)
- The new `coverage_pass` (`render.rs:311`) holds at most `1 + SUB_SAMPLES` `SurfaceHit`s for one cell on the stack. It votes on (object, part) identity and shades the winner once into the `CharacterFrame` cell. Colours are never averaged, and no buffer outlives the cell.
- Other per-frame buffers (`want`, `keys`, `done`, `thin`) hold sample counts, object/part keys and flags, never colour.
- No image, framebuffer, bloom, blur or post-process code in `crates/{omni-core,omni-scene,omni-ffi}/src`. `lib.rs:6` states no pixel image is produced.
- Scene-name grep (lantern, hill-corner, courtyard, spatial-test, bench-1000, lamplighter, wanderer) in `crates/*/src` finds only the doc example `"lantern"` in `schema.rs:172`.
- Named views are camera-only scene copies made by `assets/scenes/views/render.py` and `omni-cli --target/--zoom/--follow`. There is no engine branch.
- The coverage cap is not reached on lantern-lane: tick 100 `ray_tests` = 2,048,615 including primary rays, against `MAX_COVERAGE_TESTS` = 4M. `truncated` is false. This is a count from `RenderStats`, not a timing.

### F8 — PASS confirmed
`git ls-remote origin` at 01:31:12Z:
- `refs/tags/demo-vq-3^{}` → e1c13b9
- `refs/heads/delivery/demo-vq-3` → 50567ed
- demo-vq-1 → 3c98384, demo-vq-2 → 65a8108
- origin `main` / `integration` → 52da712

Local main a23e941 (the remote-status note only) is not on origin. That is a doc-only gap, not a blocker.

## F2 gap table (stays UNVERIFIED)

| Dimension (visual-gap.md reference note) | What I saw in demo-vq-3 output | Gap now |
|---|---|---|
| Silhouette/detail: steep roof, repeated arched warm openings, thin rails/posts, vegetation readable at scene scale | `full-lantern-lane.png`: whole house, chimney, terrace with rail posts, round trees, bushes, lamp posts. Windows are warm `MMMM`/`####` blocks, more rectangular than arched. | Roof is a uniform `v^A~` field over ~40 % of the house view (`house-f121.png`); arches do not read as arches; small props are a few cells at default zoom. |
| Character: hat rim, clothing contour, limbs, held object, changing poses | `character-f90.png`: brim, red coat, blue legs, staff, warm lantern; walk tiles change pose. At default zoom the walker is a ~18×22-cell red `X` mass. | No face or hands; hats read as black discs in `lamplighter` and `square` (R6-4); scene-scale figure is still a red block. |
| Surface glyph material: varied dense marks give form | No `@`; families differ: roof `v^A`, walls `#M I`, foliage `&%`, path `+=-`, ground `;:`. | Path and ground are long `+=-`/`;:` runs; roof shading barely varies; coat glyphs churn (R6-2). |
| Light/occlusion: warm openings on cold dark scene, bright form separation on character | Lamp on/off changes 8653 cells (2293 glyphs). The blocker changes 1304 cells, mostly the house wall (646) and ground. `lamp-door` and `square` show clear warm pools and lit walls. | Default frame is still very dark; no warm rim on characters; hats absorb the pool (R6-4). |
| Composition: layered building/terrace/rail/vegetation, then a close-up | House uncropped; terrace and trees layered; named close-ups exist. hill-corner shows two houses and the pool; the R4 black wedge is gone. | Large black margins round the diamond ground; roof planes dominate both full views; `terrace-f121` cuts the walker at the bottom edge. |
| Continuous stability | Real per-frame pan and zoom now exist. Static surfaces are stable; one-column pan is exact apart from the walker. | Thin parts widen by 2 cells under 0.5 % zoom (R6-1); coat churn 16 % (R6-2); faint ground sparkle on vertical pan (R6-3); mp4 not played. |

## Status table

| ID | Report | My verdict | Why |
|---|---|---|---|
| F1 | PASS | PASS | reproduced; no colour framebuffer; no scene-name branch; fix the 236 → 243 count (R6-5) |
| F2 | UNVERIFIED | UNVERIFIED | no reference comparison of this build; gaps above |
| F3 | UNVERIFIED | UNVERIFIED | engineering reproduced; real keyboard/mouse on the new layouts still not done |
| F4 | PASS | PASS | `build.sh` reproduced at e1c13b9; cite R5 run, not 65a8108 |
| F5 | PASS | PASS | 33 OK, 0 skips, correct library; context-manager/close/error paths ran in parity |
| F6 | PASS | PASS | all six scenes identical, same hashes as R5; controlled move real on hill-corner (486 cells) |
| F7 | UNVERIFIED | UNVERIFIED | correctness/release PASS; continuous camera now real but R6-1/R6-2 open; real input and mp4 playback not done |
| F8 | PASS | PASS | tag and branch on origin at 01:31:12Z |

Not checked: the reference reel; real keyboard/mouse; mp4 playback in a player; `dense-character-close` frames; other OS/CPU; a fresh clone from origin. Performance NOT MEASURED, by user decision.
