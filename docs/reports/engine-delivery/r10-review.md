# R10 independent review — engine-delivery acceptance at demo-vq-5 (16fd8c9)

Reviewer: kirocrew-worker chat-27 (claude-opus-5.5), read-only. I wrote none of this work.
Time: 2026-12-04 05:15–06:05 UTC (`date -u`). Platform: macOS arm64 (same machine as the integrator), cargo/rustc 1.95.0.
Checkout: `git worktree add --detach .local/review/wt-r10 demo-vq-5` → 16fd8c9 (tag object 8f7040e). Removed at the end.
Target dir: `CARGO_TARGET_DIR=.local/review/r10-target` (APFS clone of my R8 target dir; every workspace crate was rebuilt). A scratch symlink `wt-r10/target -> ../r10-target` let `render.py` find my binaries. `CARGO_BUILD_JOBS=4`, one build at a time.
No benchmark, profiling, frame-rate or memory sampling was run.
Report under review (main fa508ed): `docs/reports/engine-delivery/acceptance.md`, `visual-gap.md`, `r9-evidence/README.md`, `demo-index.md`. Commits after the tag (4fb65aa, fa508ed) change docs and `tasks.md` only (`git diff --stat demo-vq-5 fa508ed -- . ':!docs'` = `tasks.md`, 6 lines).
Reference: I did not view the reel. Reference statements below come only from the supervisor's notes in `visual-gap.md`.

All my outputs are under `.local/review/` (prefix `r10`).

## What I reproduced

| Check | Result | Evidence |
|---|---|---|
| `cargo fmt --all -- --check` | exit 0 | `r10-cargo.log` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 | `r10-cargo.log` |
| `cargo test --workspace --locked` | **249 passed**, 0 failed, 1 ignored (timing bench), 35 test binaries | `r10-cargo.log` |
| `cargo build --workspace --release --locked` | exit 0 | `r10-cargo.log` |
| `bindings/cpp/build.sh` | exit 0, "14460 checks, 0 failures", C11 smoke OK | `r10-bind/cpp-build.log`, `r10-bind.log` |
| Python unittest, `OMNI_FFI_LIB` = my `libomni_ffi.dylib` | 33 run, OK, 0 skipped | `r10-bind/py-tests.log` |
| `parity3.sh <scene> <out> 60`: lantern-lane, -lamp-off, -lamp-blocked, hill-corner, v2-uses fixture lantern, spatial-test | 21/21/21/21/21/15 files identical in Rust, C++, Python | `r10-bind/<scene>/parity3-result.txt` |
| My sha256 lines vs `r9-evidence/bindings-16fd8c9/parity3-*.txt` | identical for all six scenes (42×5, 30 lines) | sorted compare |
| hill-corner controlled entity | `controlled=[36]` | `r10-bind/hill-corner/py-stdout.txt` |
| `omni-cli render hill-corner --steps 60` with vs without `--move 1,0,0` | **332** cells differ; Python `moved.txt` byte-identical to the `--move` render | `r10-hc-still.txt`, `r10-hc-move.txt` |
| Stills (`--dump-png --after-frames 120`): full-lantern-lane, full-hill-corner, lamp-off, lamp-blocked | all four **byte-identical** to `r9-evidence/out/*.png` | `r10-stills/`, `r10-render.sh` |
| Named views via `render.py` (lantern-lane ×5, hill-corner ×4) | all nine PNGs **byte-identical** to the committed ones | `r10-stills/views-*/` |
| 720-frame lantern-lane sequence, R9 script | **720/720** text frames identical to `.local/integ/seq-r9/dense-lantern-lane`; my per-phase table equals the R9 README table exactly | `r10-seq/`, `r10-seq-diffs.tsv`, `r10_seq.py` |
| 180-frame close sequence (target 6.9,6.4,1.3, zoom 30) | **180/180** text frames identical to the integrator's | `r10-seq-close/` |
| `git ls-remote origin` at 05:55:52Z | see F8 | console |

Images I opened and looked at myself:
- full stills (half size): `r10-frames/half-full-lantern-lane.png`, `half-full-hill-corner.png`
- lamp on | off | blocked side by side (crop 1000×800 at 900,800 of each, scaled to 1500 wide): `r10-frames/lamp-on-off-blocked.png` (the integrator had not opened lamp-off / lamp-blocked)
- all nine named views: lantern-lane `house`, `lamp-door`, `terrace`, `character` (full size), `full` (1000 wide); hill-corner `square`, `lamplighter` (full size), `houses`, `full` (1000 wide)
- six consecutive raw sequence frames per tile (crop only, no scaling unless noted): `r10-frames/walk-101-106.png` (300×400 at 550,480), `panx-270-275.png` (300×400 at 580,480), `pany-310-315.png` (300×400 at 500,330), `zoomin-lamp-400-405.png` (west lamp, 140×220 at 0,360, ×2 nearest), `zoomin-400-405-half.png` (whole frames at half size), `close-60-65.png` (close sequence, 400×600 at 400,200)
- I did not play either mp4.

## Per-frame counts

### Phase table (my rerun = R9 README, 240×96 = 23040 cells)
| Phase | Changed glyphs vs previous (min / med / max) | After undoing the one-cell shift | R8 at demo-vq-4 |
|---|---|---|---|
| static (2–240) | 0 / 32 / 245 | — | 6 / 36 / 273 |
| pan x (241–300) | 3703 / 4106 / 4328 | 4 / 35 / 254 | 7 / 36 / 237 |
| pan y (301–330) | 6586 / 6737 / 6855 | 13 / 36 / 227 | 17 / 36 / 221 |
| zoom in (331–420) | 1405 / 1600 / 2035 | — | 1465 / 1695 / 2124 |
| zoom out (421–510) | 1435 / 1571 / 1779 | — | 1544 / 1671 / 1866 |
| hold (511–540) | 2 / 26 / 248 | — | 16 / 31 / 213 |

### Walker steps vs its shadow (static phase, `omni-cli --format json`, ticks 101–130, walker = object **45**)
`r10-shadow.txt`, `r10_coat.py`:
- 9 whole-cell jumps (ticks 101, 102, 105, 110, 114, 117, 119, 123, 127), one column (7) or one row (2). Same as R8.
- **Jump frames:** walker glyph changes 151–183; non-walker cells changing colour only (shadow and lantern light on the ground) **99–153**; non-walker glyph changes 4–14.
- **Held frames (21):** walker glyph changes 0–38; non-walker colour-only changes **1–34**; non-walker glyph changes 0–5.
- So the shadow and light now move in the jump frame, with the body. At R8 the shadow drifted on held frames. **R8-1's shadow part is fixed.**
- Walker cells also change colour on held frames (about 100 cells per frame), but the change is tiny: median 1/255, 90th percentile 12/255; only 92 of 4247 cell-frames change by 24 or more. Not visible.

### Same split inside the sequence PNGs, after undoing the pan shift (`r10_px.py`, `r10-px.txt`)
Body = walker glyph changes; shadow = colour-only changes within 8 cells of the walker; far = any change more than 21 cells away.

| Phase, frames | Jump frames: body / shadow | Held frames: body / shadow | Far cells per frame |
|---|---|---|---|
| static 101–115 | 153–188 / 149–167 | 22–40 / 99–154 | 0–1 |
| pan x 268–280 | 156–225 / 176–200 | 10–28 / 85–149 | 1–19 |
| pan y 308–320 | 151–203 / 197–210 | 24–54 / 105–160 | 0–3 (16 at a jump frame) |

The pan "far" cells are colour deltas of 1–5/255 on ground just outside the 21-cell box, plus 2–3 `;`↔`:` flips, all next to the walker's light pool. No sparkle elsewhere.

### Coat churn (walker 45, ticks 101–130)
| Measure | demo-vq-5 (mine) | R8 at demo-vq-4 |
|---|---|---|
| walker cells | median 240 | 260 |
| glyph change per frame, raw | median 23 (9.9 %) | 24 (9.6 %) |
| after the best whole-cell shift | 18.5 (7.9 %) | 20.5 (8.0 %) |
| red-coat cells, raw | **6.2 %** | 6.3 % |
| red-coat cells, after shift | **5.8 %** | 4.9 % |
| non-walker changes > 21 cells from the walker | 0 in every frame | 0 |

### Thin parts
- Door lamp (object **25**), zoom 30·1.005^k, k = 0..12, 120×60 (`r10_thin.py`, `r10-zoom/`): post **3 cells** wide in every frame; widest cage row 14 (k0–1), 15 (k2–8), 16 (k9–12), one cell at a time. Same as R8.
- Pan y, world-fixed cells tracked over 30 frames (`r10_track.py`): **0** far cells change (R8: 1, the west lamp post edge `!`↔`|`).
- `zoomin-lamp-400-405.png`: west lamp post stays 3 cells (blue `I` + warm `I`), cage keeps both `0000` panels and all bars in all six frames.

### Ground
- Static, pan x, pan y: far ground cells with any glyph change over 30 frames: 0 / 6 / 0; with ≥ 3 changes: 0 / 0 / 0.
- Zoom in tile: scale steps are even; patterns keep their layout. The lower-right ~40 % of each zoom frame is dark empty ground beyond the lane.

## R8 findings — fixed or open

| R8 finding | State at demo-vq-5 | Evidence |
|---|---|---|
| R8-1 Medium, walker whole-cell jumps; shadow/light drift | **Shadow part fixed; jumps remain (by design).** Shadow and light change in the jump frame (99–153 cells) and hold between (1–34). Still 9 jumps in 30 frames. Nobody has judged the stepped gait in playback. | `r10-shadow.txt`, `r10-px.txt`, `walk-101-106.png` |
| R8-2 Medium, oversized hat plates; no head/face | **Partly fixed.** Brims are narrower and a pale face band (`sssss`) now sits under the brim in `character`, `lamp-door`, `square`, `lamplighter`. The lamplighter's crown is still a wide grey `###` disc; faces have no features; in `character` the staff runs straight down the middle of the body (R10-2). | named views |
| R8-3 Medium, roofs dominate; hill-corner houses merge | **hill-corner fixed; lantern-lane open.** hill-corner: two houses with a dark gap and a tree (`full-hill-corner`, `houses`, `square`); house objects 40.2 % → 29.0 % of cells. But the camera zoomed out to do it (R10-1). lantern-lane: house still 26.9 % of cells, the blue roof is still the largest plane in `full` and `house`. | `r10-hc-f120.json`, `r10-json/f120.json` |
| R8-4 Low, stale R5 text in F1–F7 | **Fixed.** F1, F4, F5, F6, F7 cite 16fd8c9 and `r9-evidence/`; 249 passed; `ids [36]`, 332 cells. All match my run. | `acceptance.md` |
| R8-5 Low, probe numbers on a pre-tag base | **Open again.** `probes/r9/README.md` measured on base 510b49e with "walker (entity 43)". At 16fd8c9 content4 renumbered: walker 45, door lamp 25. `acceptance.md` F7 quotes "coat 6.6 % → 5.3 % (entity 43)". My tagged-build number: 6.2 % raw, 5.8 % after shift. | R10-4 |
| R8-6 Low, faint lamp pools | **Mostly fixed.** `lamp-door` shows a warm worn patch on the path and a lit wall; lamp-off removes both; blocked keeps the pool and casts a dark band on the wall (`lamp-on-off-blocked.png`). The grass under the west lamp is still unlit in the zoom tile. | images |
| R8-7 Low, thin post edge flips on pan y | **Fixed.** 0 far cells change in pan y; new test `one_row_pan_keeps_thin_post_edges_steady` passes. | `r10_track.py` output |

## Lamp-off test change (content4, `scene_samples.rs`)
The diff adds `lamp-door-pool` to the lights that must switch off with `lamp-door`. For every other light the assertion is unchanged: `a.enabled && !switched == b.enabled`, and positions must match. The scene data agrees: `lantern-lane-lamp-off.json` turns off exactly `lamp-door` and `lamp-door-pool`; the other 6 of 8 lights stay on; `-blocked` keeps all 8. **It is not weaker:** with the pool found, the test now also requires the pool to be off in the off variant (stricter than before). Small holes, Low (R10-6): `pool` is an `Option`, so a renamed pool silently drops that check; there is no assert that the pool is on in the base scene; `zip` would hide a different light count (that one predates content4).

## F1 re-check (no 3D colour framebuffer, no scene-name branch)
- core5 changes (`render.rs`, `surface.rs`, `light.rs`): a per-entity `draw_shift` (`Vec<Vec3>`) and shifted bounds (`Vec<Option<Aabb>>`); hits, lighting and shadow rays use the shifted parts; thin parts get a view-facing normal before shading. No colour buffer is added. The per-frame buffers in `coverage_pass` are still `want`, `thin`, `keys`, `done`, `parts` (modes, masks, ids, flags). The only `Vec<Rgb>` is the palette (`material.rs:21`).
- `grep -rniE "framebuffer|image::|RgbImage|bloom|blur|post.?process|pixel"` in `crates/{omni-core,omni-scene,omni-ffi}/src`: only `lib.rs:6` ("No pixel image of the 3D scene is ever produced") and cell-aspect docs.
- Scene/asset-name grep (lantern, hill-corner, courtyard, spatial-test, bench-1000, lamplighter, wanderer, lamp-door) in `crates/*/src`: doc comments only (`render.rs:240`, `surface.rs:369`, `schema.rs:172`). No string compares on names (`== "`, `.name ==`, `starts_with("`, `contains("`, `id.as_deref() == Some`: none in src). Rigged vs static is decided by `asset.walk().is_some()`; thin vs compact by shape.
- Verdict: **F1 PASS confirmed.**

## Findings at demo-vq-5

Severity: **High** = a claim or status is wrong, or evidence does not show what it says. **Medium** = a real gap the report should state. **Low** = wording or reproducibility.

No High findings. Every status label in `acceptance.md` matches what I reproduced.

### R10-1 — Medium (F2) — hill-corner split by zooming out: figures 40 % smaller, frame darker
- `hill-corner.json` camera: zoom 15.5 → **13.0**, target (7.5, 7.5, 2.1) → (8.5, 7.3, 2.6).
- Default frame, tick 120: wanderer 245 → **146** cells, lamplighter 258 → **156** (0.6–0.7 % of the frame each). Median fg luma 74 → **61**. The top ~18 % of the frame is empty dark sky. Both outer eaves touch the frame edge (house-a 2, house-b 4 edge cells).
- R9 notes say the houses stand apart (true) but do not say the figures shrank or the frame got darker.
- Fix: say it in `visual-gap.md` R9. Then move the houses further apart in world space (or turn one) and bring zoom back near 15.5, or lower the target so the sky band shrinks.

### R10-2 — Medium (F2) — the "thin lamp post crossing the walker" is the walker's own staff
- `character` view frame (`views-lantern-lane/character.json`): the `|||` column through the middle of the coat (cols ~50–56, rows 20–50) is object 45 (the walker), not a lamp. The door-lamp post (object 25) sits at the right edge, cols 74–80.
- `characters.json` gives both figures a `staff` part; it is drawn down the body's centre line and splits the torso in `character`, `lamp-door` and `close-60-65`.
- R9 README and `visual-gap.md` R9 call it "a thin lamp post". The fix differs: move the staff to the side hand or angle it, in the character asset.

### R10-3 — Low (F2) — lantern-lane roof still dominates; large dark areas
- Default lantern-lane: house 26.9 % of cells (same as R8); in `house-f121` the blue roof is the largest plane and the upper-left ~40 % is empty sky. Dormers are small (`nnn`/`MM`, about 6 cells).
- `terrace-f121`: upper right ~30 % empty; the terrace is dim brown.
- Zoom tiles: the lower right ~40 % is dark ground.
- The integrator lists the dark areas. The roof dominance is not in the R9 notes.

### R10-4 — Low — core5 probe numbers are on base 510b49e with old ids
- `probes/r9/README.md`: "walker (entity 43)", "before = 510b49e". At 16fd8c9 the walker is 45 and the door lamp 25.
- `acceptance.md` F7 cites "coat glyph churn median 6.6 % → 5.3 % (entity 43)" as if on the tagged build.
- On 16fd8c9: red coat 6.2 % raw, 5.8 % after shift (R8: 6.3 / 4.9). After the shift it is slightly worse than demo-vq-4, not better.
- Fix: cite the tagged-build numbers in F7 with ids 45 and 25, and say the probe ran on the pre-content4 base.

### R10-5 — Low (F6 wording) — the parity "lamp-off" stage switches the moon
- `run_scene.py` switches light index 0. In lantern-lane and hill-corner light 0 is `moon`.
- So "lamp off and on change cells" in F6 is really moon off/on. Parity is still valid, and the scenario does control a light (F4 met). It does not show the door lamp switched through the bindings.
- Fix: say "light 0 (moon)" in F6, or add a `--light <index>` choice that targets `lamp-door`.

### R10-6 — Low — lamp-off test has small holes (not weaker)
- See the section above. Fix: `.unwrap()` the `lamp-door-pool` lookup, assert it is enabled in the base, and assert equal light counts.

### R10-7 — Low (F2) — the lamplighter's held lantern reads grey
- `lamplighter-f121` and `square-f121`: the held `0000` lantern blocks are grey-white, while the post lamp heads are warm. The walker's lantern in `character` is warm.
- Check the lantern's emissive material on the lamplighter asset.

## F2 gap table (stays UNVERIFIED)

| Dimension (visual-gap.md reference note) | What I saw in demo-vq-5 output | Gap now |
|---|---|---|
| Silhouette/detail: steep roof, repeated arched warm openings, thin rails/posts, vegetation readable at scene scale | lantern-lane: steep roof with v/A shingles and course lines, chimney with two glow cells, two small lit dormers, arched `MMMM` windows with `nnn` surrounds on the gable, timber terrace with posts and rail, hedges with red flowers, round trees and pines. hill-corner: two separate houses, each with chimney, tree between. Lamp cages and posts keep shape under zoom. | lantern-lane roof is still the largest plane (R10-3). Arch rings and keystones not distinct at `terrace` zoom. Small props a few cells at default zoom. hill-corner eaves touch the frame edge. |
| Character: hat rim, clothing contour, limbs, held object, changing poses | Narrower brims with a pale rim; pale face band under the brim; red or blue coat with `)` folds; blue legs in stride; dark boots; held lantern; legs change pose frame to frame (`close-60-65`). | Faces have no features; no hands seen; the staff splits the body down the middle (R10-2); lamplighter crown still a wide grey disc; lamplighter lantern grey (R10-7); at hill-corner default each figure is ~150 cells, 0.6 % of the frame (R10-1). |
| Surface glyph material: varied dense marks give form | Roof `vA^` with `I` courses; walls `#N*`; windows `M`; timber `]|`; foliage `&%8`; path brick rhythm `+=-` with dark curbs; worn patches; ground `;:`. No `@`. | Path still long `+=-` runs; ground a uniform `;:` lattice over large areas. |
| Light/occlusion: warm openings on cold dark scene, bright form separation on character | Warm windows, dormers and chimney glow against the cold blue roof; warm door wall and worn pool at the door lamp; lamp off removes them; the blocker throws a dark band on the wall (`lamp-on-off-blocked`); strong warm square in hill-corner. | Default frames dark: median fg luma 74 (lantern-lane), 61 (hill-corner, was 74). Grass under the west lamp unlit. No warm rim light on the characters. |
| Composition: layered building/terrace/rail/vegetation, then a close-up | Full views uncropped; named close-ups for house, terrace, lamp-door, character, square, lamplighter. hill-corner reads as two houses round a lit square. | Large empty dark areas: top sky in full and `house` views, upper right in `terrace`, lower right in zoom frames. hill-corner zoomed out to fit (R10-1). |
| Continuous stability | Static surfaces exact; pan x / pan y residue median 35 / 36, all next to the walker; 0 far cells flip on pan y; thin parts steady under zoom; shadow and light move with the body in the jump frame; coat red 6.2 % raw. | Walker still moves in whole-cell jumps (9 per 30 frames), which nobody has judged in playback. mp4 not played by anyone. |

## F1–F8 status

| ID | Report | My verdict | Why |
|---|---|---|---|
| F1 | PASS | PASS | 4 checks reproduced with `--locked` (249 passed, 1 ignored); no colour framebuffer; no scene-name branch |
| F2 | UNVERIFIED | UNVERIFIED | no reference comparison of this build; gaps above (R10-1, R10-2, R10-3, R10-7) |
| F3 | UNVERIFIED | UNVERIFIED | both layouts render from the same libraries and schema; real keyboard/mouse on the new layouts still not done |
| F4 | PASS | PASS | `build.sh` reproduced at 16fd8c9: 14460 checks, 0 failures, C11 smoke OK |
| F5 | PASS | PASS | 33 OK, 0 skipped, with my library |
| F6 | PASS | PASS | all six scenes identical; same sha256 lines as R9; set_input alone 332 cells, `ids [36]`; "lamp" stage is the moon (R10-5) |
| F7 | UNVERIFIED | UNVERIFIED | correctness/release PASS; R8-1 shadow and R8-7 fixed; real input, mp4 playback and the stepped-gait judgement not done; F7 coat number is from the pre-tag base (R10-4) |
| F8 | PASS | PASS | `git ls-remote origin` 05:55:52Z: `refs/tags/demo-vq-5` 8f7040e → 16fd8c9, `refs/heads/delivery/demo-vq-5` 4fb65aa; demo-vq-1..4 unchanged; origin `main`/`integration`/HEAD 52da712. Local fa508ed is not on origin (doc-only). |

Not checked: the reference reel; real keyboard/mouse; mp4 playback; the contact sheets; hand or face detail at any zoom other than the named views; other OS/CPU; a fresh clone from origin. Performance NOT MEASURED, by user decision.
