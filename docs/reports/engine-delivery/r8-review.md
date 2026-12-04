# R8 independent review — engine-delivery acceptance at demo-vq-4 (19ad5f6)

Reviewer: kirocrew-worker chat-26 (claude-opus-5.5), read-only. I wrote none of this work.
Time: 2026-12-04 03:14–03:40 UTC (`date -u`). Platform: macOS arm64, same machine as the integrator, rustc 1.95.0.
Checkout: `git worktree add --detach .local/review/wt-r8 demo-vq-4` → 19ad5f6 (tag object 525f57d). Removed at the end.
Target dir: `CARGO_TARGET_DIR=.local/review/r8-target` (an APFS clone of my R6 target dir, then rebuilt). Inside the worktree a scratch symlink `target -> ../r8-target` let `assets/scenes/views/render.py` find the binaries.
No benchmark, profiling, frame-rate or memory sampling was run.
Report under review (main 510b49e): `docs/reports/engine-delivery/acceptance.md`, `visual-gap.md`, `r7-evidence/README.md`, `demo-index.md`.
The R7 report commits (9a20160, 510b49e) come after the tag and change docs and `tasks.md` only (`git diff --stat 19ad5f6 510b49e -- . ':!docs'` = `tasks.md`, 6 lines).
Reference: I did not view the reel. Reference statements below come only from the supervisor's notes in `visual-gap.md`.

## What I reproduced

| Check | Result | Evidence (under `.local/review/`) |
|---|---|---|
| `cargo fmt --all -- --check` | exit 0 | `r8-cargo.log` |
| `cargo clippy --workspace --all-targets -- -D warnings` | exit 0 | `r8-cargo.log` |
| `cargo test --workspace` | **247 passed**, 0 failed, 1 ignored (35 test binaries) | `r8-cargo.log` |
| `cargo build --workspace --release` | exit 0 | `r8-cargo.log` |
| `bindings/cpp/build.sh` | exit 0, "14460 checks, 0 failures", C11 smoke OK | `r8-bind/cpp-build.log`, `r8-bind.log` |
| Python unittest, `OMNI_FFI_LIB` = my `libomni_ffi.dylib` | 33 run, OK, 0 skipped | `r8-bind/py-tests.log` |
| `parity3.sh <scene> <out> 60` on lantern-lane, -lamp-off, -lamp-blocked, hill-corner, v2-uses fixture lantern, spatial-test | 21/21/21/21/21/15 files identical in Rust, C++, Python; 0 DIFF lines | `r8-bind/<scene>/parity3-result.txt` |
| My sha256 lines vs `r7-evidence/bindings-19ad5f6/parity3-*.txt` | identical for all six scenes (42/42/42/42/42/30 lines) | sorted-line compare |
| hill-corner controlled entity | `controlled=[36]` | `r8-bind/hill-corner/py-stdout.txt` |
| `omni-cli render hill-corner --steps 60` with vs without `--move 1,0,0` | **518** cells differ; Python `moved.txt` byte-identical to the `--move` render | `r8-hc-still.txt`, `r8-hc-move.txt` |
| Stills (`omni-desktop --dump-png --after-frames 120`): full-lantern-lane, full-hill-corner, lamp-off, lamp-blocked | all four **byte-identical** to the committed `r7-evidence/out/*.png` | `r8-stills/` |
| Named views via `render.py` (lantern-lane ×5, hill-corner ×4) | all nine PNGs **byte-identical** to the committed ones | `r8-stills/views-*/` |
| 720-frame lantern-lane sequence, R7 script (one camera command per frame) | 720 PNG + 720 `.txt`; **720/720 text frames identical** to the integrator's `.local/integ/seq-r7/dense-lantern-lane` | `r8-seq/`, `r8_seq.py` |
| `omni-cli render --format json` ticks 100–130, 240×96 | walker and coat churn | `r8-json/`, `r8_coat.py` |
| `omni-cli render` door lamp (entity 23 in this scene), zoom 30·1.005^k, k=0..12, tick 120, 120×60 | thin-part widths | `r8-zoom/`, `r8_thin.py`, `r8-thinw/` (R7's `thin_width.py`) |
| `git ls-remote origin` at 03:37:53Z | see F8 | console |
| `ffprobe` on `dense-lantern-lane.mp4` | 720 frames, 60/1 fps, 12.000 s, yuv420p | console |

Images I opened and looked at myself:
- full views: `r8-stills/full-lantern-lane.png` (as a half-size copy), `full-hill-corner.png` (half size; the integrator had not opened it)
- side-by-side crop lamp on | off | blocked: `r8-frames/lamp-on-off-blocked.png` (crop 1000×800 at 900,800 of each, scaled to 1500 wide)
- named views, full size: `views-lantern-lane/character-f90.png`, `house-f121.png`, `lamp-door-f90.png`, `terrace-f121.png` (the integrator had not opened the last two); `views-hill-corner/square-f121.png`, `lamplighter-f121.png`
- consecutive raw sequence frames, tiles I made (crop, nearest-neighbour scale, nothing else): `r8-frames/walk-101-106.png` (crop 300×200 at 560,560, ×2), `pany-310-315.png` (crop 300×200 at 520,440, ×2), `zoomin-400-405.png` (crop 400×300 at 400,330, ×1.5), `zoomin-lamp-400-405.png` (west lamp, crop 140×220 at 0,360, ×2, 6 frames in a row)
- I made `r8-frames/panx-270-275.png` but did not open it; pan x is judged from the counts below.
- I did not play either mp4 in a player.

Not opened: `views-hill-corner/houses-f121.png`, both `full-f121.png` views, `dense-character-close` frames and sheet.

## Per-frame change counts (r7 continuous sequence, my rerun, 240×96 = 23040 cells)

Phases: 2–240 static, 241–300 `pan 1,0`, 301–330 `pan 0,1`, 331–420 `zoom 1.005`, 421–510 `zoom 0.995`, 511–540 hold, 541 reset. Full table: `r8-seq-diffs.tsv`.

| Phase | Changed glyphs vs previous (min / median / max) | After undoing the one-cell shift | R6 (demo-vq-3) |
|---|---|---|---|
| static (walker) | 6 / 36 / 273 | — | 34 / 65 / 270 |
| pan x | 3886 / 4327 / 4553 | 7 / 36 / 237 | 45 / 65 / 94 |
| pan y | 6718 / 6909 / 7017 | **17 / 36 / 221** | 76 / 152 / 225 |
| zoom in | 1465 / 1695 / 2124 | — | 1401 / 1591 / 1893 |
| zoom out | 1544 / 1671 / 1866 | — | 1392 / 1547 / 1700 |
| hold | 16 / 31 / 213 | — | 38 / 53 / 65 |
| reset | 18007 (frame 541) | — | 20505 |

These match the integrator's `r7-evidence/README.md` table exactly.

**Ground sparkle** (world-fixed cells tracked over 30 frames, `r8_track.py`):

| Phase | Cells ≥ 100 columns from the walker that change | Of those, ≥ 3 changes | R6 |
|---|---|---|---|
| static | 0 | 0 | 0 / 0 |
| pan x | 6 | 0 | 15 / 0 |
| pan y | 1 | 1 | 156 / 130 |

The one pan-y cell is row 75, col 40, an edge of the west lamp post: `!!!!|||||!!!!|||…` (5 flips in 30 frames). All other changed cells sit in the 16×40 blocks round the walker.

**Walker** (`wanderer`, object 43 in this scene), default camera, ticks 101–130 (`r8_coat.py`):

| Measure | demo-vq-4 | R6 at demo-vq-3 |
|---|---|---|
| walker cells | median 260 | 258 |
| glyph changes per frame, same cell, raw | median 24 (9.6 %); 21 hold frames 0–30, 9 step frames 102–127 | 46.5 (18.5 %) |
| after the best whole-cell shift | median 20.5 (**8.0 %**) | — |
| red-coat cells, raw | **6.3 %** | 16.3 % |
| red-coat cells, after shift | **4.9 %** | — |
| static-object changes per frame | 1 / 7 / 11, **0** more than 21 cells from the walker | 3–12, 0 far |

The figure now moves in whole-cell steps: 9 steps in 30 frames, each one column (7) or one row (2). Between steps, the coat glyphs hold (`walk-101-106.png`: `xXxx`, `xxxx+`, `XXXxxx` repeat one column apart).

**Thin-part width under slow zoom** (door lamp, entity 23, k = 0..12):
- The post is 3 cells wide in every frame (`r8_thin.py`; R6 saw 2 → 4 cells in one step).
- The widest cage row goes 14, 14, 15 (k2–k8), 16 (k9–k12): one cell at a time.
- R7's own `thin_width.py` on this build: 155 straight-run row pairs, largest change 1 cell, 0 steps ≥ 2, no frame without the object.
- In the sequence (`zoomin-lamp-400-405.png`), the west lamp post stays 3 cells and the cage keeps both `0000` panels and all bars.

## R6 findings — fixed or open

| R6 finding | State at demo-vq-4 | Evidence |
|---|---|---|
| R6-1 Medium, thin parts widen under zoom | **Fixed.** Post steady at 3 cells; cage width changes by at most 1 cell per step. Test `drawn_width_changes_by_at_most_one_cell_per_one_percent_zoom` exists and passes. | `r8_thin.py` output, `r8-thinw/`, `zoomin-lamp-400-405.png` |
| R6-2 Medium, coat and lantern churn | **Fixed (reduced to a small residue).** Red-coat change 16.3 % → 6.3 % raw, 4.9 % after the step shift. The lantern is drawn as a compact part; its `0000` block keeps its outline in the walk tile. Cost: the figure now jumps by whole cells (R8-1). | `r8_coat.py`, `walk-101-106.png` |
| R6-3 Low, vertical-pan ground sparkle | **Fixed.** Pan-y residue median 152 → 36, same as pan x. Far cells changing 156 → 1. Test `one_row_pan_shifts_world_ground_texture_by_exactly_one_row` exists and passes. | `r8-seq-diffs.tsv`, `r8_track.py` |
| R6-4 Medium (F2), hats read as black holes | **Fixed as stated.** Hats now have a pale blue rim and grey `###` fill in `lamplighter`, `square` and `character`. A new hat problem remains (R8-2). | images above |
| R6-5 Low, stale numbers | **Fixed for the R5 items** (243, F4/F5 cite e1c13b9, 486 vs 1875, lamp-on note). The same kind of staleness is back for R7 (R8-4). | `acceptance.md` |
| R6-6 Low, evidence media | **Fixed in wording.** F7 says "decoded frames viewed; mp4 playback left to the supervisor". The R7 mp4 is still yuv420p. Nobody, including me, has played it. | `ffprobe`, `acceptance.md` F7 |

## Findings at demo-vq-4

Severity: **High** = a claim or status is wrong, or evidence does not show what it says. **Medium** = a real gap the report should state. **Low** = wording or reproducibility.

No High findings. Every status label in `acceptance.md` matches what I reproduced.

### R8-1 — Medium (F2/F7) — the walker now moves in whole-cell jumps
- `posed_on_screen` (`render.rs:163-194`) shifts rigged figures by up to half a cell so their anchor sits on a cell lattice. This is what removed the coat churn.
- Result at the default camera: the figure holds still for 2–4 frames, then jumps one column or one row (9 jumps in ticks 101–130). Raw walker change alternates about 10 cells (hold) and 102–127 cells (jump).
- Lights and shadows use the true position (`surface.rs:187` `offset`). So the drawn figure and its own shadow and lantern light can be up to half a cell apart. The 1–11 static-object changes per frame near the walker are that shadow and light moving smoothly while the body does not.
- This is a fair trade, but it is a visible motion style (stair-step gait at about 18 jumps per second). Nobody has judged it in playback.
- Fix: name it in F7 and `visual-gap.md` as a known motion trait, and have the supervisor judge it in the mp4. If it reads as jitter, snap the light/shadow anchor too, or snap only when the zoom is small.

### R8-2 — Medium (F2) — hats are oversized plates; heads and faces do not read
- `square-f121.png` and `lamplighter-f121.png`: each hat is a round disc wider than the torso, filled with grey `###`, ringed in blue. It reads as a plate or shield, not a brim over a head.
- Default camera, frame 310 text (rows 46–53, cols 117–131): the hat is a `~~######~~` disc, then a row `O=Xx:::::+` where the head should be. There is no lit face or head shape under the brim.
- `character-f90.png`: the pale `ooo`/`sss` rim reads well; the crown is a dark band sitting straight on the coat.
- The reference notes ask for a "broad hat rim" and "bright form separation". The rim exists now; the head under it does not.
- Fix: shrink the brim radius in the character assets, add a lit head/face part below it, and check `square`, `lamplighter` and the default frame.

### R8-3 — Medium (F2) — roofs dominate both layouts; hill-corner houses merge
- hill-corner default (`full-hill-corner.png`, not opened by the integrator): the two roofs join into one blue `vA` field across the top half. A pine shows between the peaks. The two houses read as one mass. House objects own **40.2 %** of all cells (`r8-hc-f120.json`).
- lantern-lane default: the house owns 26.9 % of cells; the roof is still the biggest plane (the integrator says so too).
- The slate rows, eave and dormer are new and visible in `house-f121.png`. The windows have `NN` surrounds but still read as rectangles, not arches.
- Each character owns about 1.1 % of the frame (245–261 cells).
- Fix: move the hill-corner houses apart or turn one, so each roof reads alone. Break the lantern-lane roof with another dormer or chimney light.

### R8-4 — Low — stale R5 text in the main F1–F7 sections
- The header says "Sections not marked R5 below were judged on demo-vq-2 and still hold: R5 changed assets and core sampling only." R7 changed the core renderer too (`render.rs` +234/−88 lines).
- F1 still says "243 passed … at e1c13b9". The build judged is 19ad5f6: 247 passed, 1 ignored (only in the R7 table).
- F4 and F5 cite the e1c13b9 run; F6 lists `ids [25]` and 486 cells. At 19ad5f6 it is `ids [36]` and 518 cells. The F7 rows still point at `r5-evidence`.
- The R7 table has the right numbers, so no status is wrong. A reader of F1–F7 alone gets the old build.
- Fix: update F1, F4, F5, F6 and F7 to cite 19ad5f6 and `r7-evidence/`, or say at the top of each that the R7 table supersedes it.

### R8-5 — Low — R7 probe numbers were measured before content3, not on the tagged build
- `probes/r7/README.md` measures entity 9 (door lamp) and 29 (walker) on base a23e941. content3 renumbered the scene: at 19ad5f6 the door lamp is 23 and the walker is 43 (entity 9 is now `patch-2`).
- The R7 acceptance table gives no thin-width or coat number for 19ad5f6.
- My numbers on the tagged build agree with the probe's claims (post steady, ≤ 1-cell steps; coat 4.9 % after the step shift vs the probe's 7.1 %).
- Fix: cite these numbers on 19ad5f6 in F7, with the new entity ids.

### R8-6 — Low — lamp pools on the ground are faint away from the square
- `lamp-door-f90.png`: the door wall and doorway are warm. The pool on the path is hard to see.
- In the zoom tile, the west lamp's glass is warm but the grass under it is not lit.
- `square-f121.png` (hill-corner) shows a strong warm pool.
- The integrator already says "default frame still dark overall". This is the same gap seen close up.

### R8-7 — Low — one thin post edge still flips on vertical pan
- Row 75, col 40 (west lamp post edge) flips `!`↔`|` 5 times in 30 pan-y frames. No other far cell does.
- Too small to see in the tiles. Recorded so the next pan test can include a thin post.

### F1 — confirmed PASS (re-check of the colour-framebuffer and scene-name rules)
- `coverage_pass` (`render.rs:412`) holds at most `1 + THIN_SAMPLES` (17) `SurfaceHit`s for one cell on the stack. `pick` votes on object/part identity, and the winner is shaded once into the `CharacterFrame` cell. Colours are never averaged.
- The other per-frame buffers (`want`, `thin`, `keys`, `done`, `parts`) hold sample modes, part bit masks, object/part keys and flags, never colour.
- The R7 figure snap moves posed part frames only (`Posed::shift`). It creates no image.
- `grep -rniE "framebuffer|image::|RgbImage|bloom|blur|post.?process|pixel"` in `crates/{omni-core,omni-scene,omni-ffi}/src`: only `lib.rs:6` ("No pixel image of the 3D scene is ever produced") and cell-aspect docs. The only `Vec<Rgb>` is the palette (`material.rs:21`).
- Scene-name grep (lantern, hill-corner, courtyard, spatial-test, bench-1000, lamplighter, wanderer) in `crates/*/src`: only doc comments (`render.rs:206`, `surface.rs:335`, `schema.rs:172`). No string compare on names (`== "`, `.name ==`, `starts_with("`, `contains("`: none).
- Thin vs compact parts are decided by shape (`is_elongated`, aspect ≥ 3, under 3 cells on screen), not by part name.

### F8 — PASS confirmed
`git ls-remote origin` at 03:37:53Z:
- `refs/tags/demo-vq-4^{}` → 19ad5f6 (tag object 525f57d)
- `refs/heads/delivery/demo-vq-4` → 9a20160
- demo-vq-1 → 3c98384, demo-vq-2 → 65a8108, demo-vq-3 → e1c13b9
- origin `main`, `integration` and HEAD → 52da712

Local main 510b49e (the remote-status record) is not on origin. That is doc-only, not a blocker.

## F2 gap table (stays UNVERIFIED)

| Dimension (visual-gap.md reference note) | What I saw in demo-vq-4 output | Gap now |
|---|---|---|
| Silhouette/detail: steep roof, repeated arched warm openings, thin rails/posts, vegetation readable at scene scale | `house-f121`: chimney, slate rows with course lines, eave, lit dormer, windows with `NN` surrounds, planters, door lamp. `terrace-f121`: rail posts and terrace readable; trees, bushes, grass clumps. Lamp cages and posts hold their shape under zoom. | Roof is still the largest plane; on hill-corner the two roofs merge into one field (R8-3). Windows read as rectangles more than arches. Small props are a few cells at default zoom. |
| Character: hat rim, clothing contour, limbs, held object, changing poses | `character-f90`: pale rim, red coat with `)` folds, staff, blue legs, dark boots, `0000` lantern. Lamplighter: blue coat, raised lantern on the staff. Walk tiles change pose. | No head or face under the hat; hats are oversized plates in `square`/`lamplighter` (R8-2). At default zoom each figure is ~1 % of the frame, a red or blue `X` mass. |
| Surface glyph material: varied dense marks give form | Roof `vA^` with `I` courses, walls `#N*`, windows `M`, foliage `&%8`, path `+=-` with dark curbs, ground `;:` with patches. No `@`. | Path still long `+=-` runs; ground is a uniform `;:` lattice over large areas. |
| Light/occlusion: warm openings on cold dark scene, bright form separation on character | Warm windows and dormer against a cold blue roof. Lamp off removes the wall glow; the blocker throws a `!!!` shadow streak on the wall (`lamp-on-off-blocked.png`). `square` has a strong warm pool and lit walls. | Default frames are dark (median fg luma 73–75 of 255). Ground pools under the door and west lamps are faint (R8-6). No warm rim light on the characters. |
| Composition: layered building/terrace/rail/vegetation, then a close-up | lantern-lane: ground fills the frame (0 empty cells at 240×96), house uncropped, terrace and trees layered, walker on the path. Named close-ups frame house, terrace, door, characters. `terrace-f121` now holds the whole walker. | hill-corner top half is one roof mass (R8-3). A dark sky band remains above the house in `house-f121`. |
| Continuous stability | Static surfaces stable; pan x and pan y exact apart from the walker (median 36); thin parts steady under zoom; coat change 4.9 % after shift. | Walker moves in whole-cell jumps; its shadow/light move smoothly (R8-1). mp4 not played by anyone. |

## Status table

| ID | Report | My verdict | Why |
|---|---|---|---|
| F1 | PASS | PASS | 4 checks reproduced (247 passed, 1 ignored); no colour framebuffer; no scene-name branch; F1 text cites the old count (R8-4) |
| F2 | UNVERIFIED | UNVERIFIED | no reference comparison of this build; gaps above (R8-1, R8-2, R8-3, R8-6) |
| F3 | UNVERIFIED | UNVERIFIED | both layouts render from the same libraries; real keyboard/mouse on the new layouts still not done |
| F4 | PASS | PASS | `build.sh` reproduced at 19ad5f6, 14460 checks, 0 failures; F4 text cites e1c13b9 (R8-4) |
| F5 | PASS | PASS | 33 OK, 0 skipped, my library; close/context-manager/error paths ran in parity |
| F6 | PASS | PASS | all six scenes identical, same sha256 lines as R7; set_input alone 518 cells, `ids [36]` |
| F7 | UNVERIFIED | UNVERIFIED | correctness/release PASS; R6-1/2/3 fixed; real input, mp4 playback and the step-motion judgement (R8-1) not done |
| F8 | PASS | PASS | tag and delivery branch on origin at 03:37:53Z |

Not checked: the reference reel; real keyboard/mouse; mp4 playback in a player; `dense-character-close` frames; `houses-f121` and both `full-f121` named views; the pan-x tile I made; `--locked` on the cargo checks (I ran without it; `Cargo.lock` was not changed); other OS/CPU; a fresh clone from origin. Performance NOT MEASURED, by user decision.
