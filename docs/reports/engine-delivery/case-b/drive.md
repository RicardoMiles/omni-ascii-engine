# Case B drive and follow: B2 / B3 / B4 / B6 evidence (content10)

Branch `wt/vq-content10`, base `45a4d71` (Case B freeze N4, ADR 0007).
Performance: NOT MEASURED (this round measures no cost).

## What runs
| Part | Path |
|---|---|
| v3 scene (rover leader, pod companion, 4 mounted spot headlamps + moon = 5 lights) | `assets/scenes/case-b-drive.json` |
| same scene with the 4 headlamps disabled (`"enabled": false`; B3 control) | `assets/scenes/case-b-drive-lamps-off.json` |
| generator for both (and the unchanged `case-b-static.json`) | `assets/scenes/gen/case_b.py` |
| views (`full` at the start poses) | `assets/scenes/views/case-b-drive.views.json` |
| Rust follow controller, writes the target script | `examples/case_b_follow.rs` |
| target script (frozen format, for C++/Python replay) | `case-b-drive.targets.txt` |
| per-step state, B4 numbers | `b4/state.csv`, `b4/b4-stats.txt`, `tools/b4_stats.py` |
| `.ocf` → PNG/raw rasteriser, glyph masks | `tools/ocf_raster.py`, `tools/glyph-masks.json` |

Scene: version 3, seed 1205, world (-30,-30,-1)..(46,46,10), frame 480×256,
fixed oblique camera (yaw 45, pitch 35.264, zoom 17.5, target 10.56,5.18,1.0).
Run: 1200 fixed steps of 1/60 s (20 s). The camera never follows the cars.
(Until R15 the frame was 480×192 at zoom 15, target 5.9,5.3,1.0; see "R15" below.)

```
export CARGO_TARGET_DIR=$PWD/target
cargo build --release -p omni-scene --example case_b_follow   # needs the manifest entry below
./target/release/examples/case_b_follow assets/scenes/case-b-drive.json 1200 targets.txt \
    --state state.csv --frames /tmp/cbf --every 1
# replay the script instead of running the controller:
./target/release/examples/case_b_follow assets/scenes/case-b-drive.json 1200 out.txt \
    --replay targets.txt --frames /tmp/cbf3 --every 100
python3 tools/b4_stats.py state.csv
python3 tools/ocf_raster.py png tools/glyph-masks.json /tmp/cbf/f00420.ocf f00420.png
python3 tools/ocf_raster.py raw tools/glyph-masks.json /tmp/cbf | ffmpeg -f rawvideo \
    -pix_fmt rgb24 -s 2880x2304 -r 60 -i - -c:v libx264 -crf 26 -pix_fmt yuv420p out.mp4
```

### Manifest entry the integrator must add (not added here; files outside my ownership)
`crates/omni-scene/Cargo.toml`:
```
[[example]]
name = "case_b_follow"
path = "../../examples/case_b_follow.rs"
```
Without it the example is not built or linted by `cargo clippy --workspace --all-targets`.

## Controller (frozen N4 numbers)
Leader script (`SCRIPT` in the example; route mirrored in `case_b.py`): forward 6 s at 2.5;
turn left to 90° (60°/s → 1.5 s); forward 4 s; turn right to 45° (0.75 s); stop 3 s;
restart forward 4 s; then hold. Phases in steps: 1–360, 361–450, 451–690, 691–735,
736–915, 916–1155, 1156–1200.

Companion: trail ring of 600 leader poses; target = newest trail pose ≥ 6.0 behind;
hold at ≤ 6.25, go at > 6.75, hard minimum 4.6 centre distance. Scene limits: rover
speed 2.5 / 60°/s, pod 3.5 / 90°/s.

**Reading of the stop rule (for the integrator to confirm):** the example holds at
trail distance ≤ 6.25 only while the leader is still (or below 4.6 at any time). Applied
literally while both cars move, the rule would hold the pod every time it reaches 6.0
behind a moving leader and restart it 0.75 later, so the pod would stop and start about
every 0.3 s. The settle row in N4 ("after the leader stops") matches this reading.

Script format: line 1 `omni-pose-targets 1`, `#` comment lines, then
`step object x y z yaw` (shortest f32 decimal, yaw in radians), leader then pod, both every
step; the targets of line `step` are set before the `step`-th call to `step()`.

## Results
| Check | Result | Evidence |
|---|---|---|
| determinism | two runs: target scripts, state CSVs and the 13 sampled `.ocf` frames byte-identical | commands above, `cmp` |
| replay | `--replay` of the script: 1200/1200 pose rows equal, 13/13 sampled frames byte-identical | same |
| B2 turning, stop/go | rover turns 90° left then 45° right, stops 3 s and restarts; pod follows on the trail | `b2/drive-f00000…f01200.png` (0, 300, 400 mid-turn, 720 second turn, 800 stopped, 1000 restart, 1200) |
| B2 camera | pan 6,0, zoom 1.5 and reset on the drive scene in a real omni-desktop window, scripted (`--input-script`); reset frame byte-identical to the start frame | `b2/desktop-camera-*.png` |
| B3 headlamps light the ground | changed cells lamps on vs off at the same poses: 4573 / 4644 / 4471 / 4934 / 2329 of 92160 at steps 0 / 420 / 600 / 960 / 1200 (cells ≥ 30 brighter fg: 1656 / 2318 / 2356 / 2771 / 1371) | `b3/lamps-{on,off}-f00420.png`, `-f00960.png` |
| B3 blocked by an obstacle | at step 420 the rover's beam hits the `crates` stack: its facing side is lit, the ground behind it stays dark while the grass beside it is lit; at step 960 a bush in the beam leaves a dark gap in the lit road | `b3/crates-on-vs-off-f00420-crop.png` (crop 960×720 at 1440,640, left on, right off), `b3/lamps-on-f00960.png` |
| B4 spacing | trail distance min 6.000, median 6.083, max 6.792; centre distance min 5.026 (≥ 4.6) | `b4/b4-stats.txt` |
| B4 turn bounds | max turn rover 60.000°/s (limit 60), pod 60.014°/s (limit 90); pod speed max 3.5 (limit 3.5) | same |
| B4 stop/go | 4 mode switches: go 20, hold 737, go 934, hold 1157; no oscillation; settled 30 steps after the leader stops (limit 120) | same |
| B6 continuous run | every frame 0–1200 (1201 frames, 20 s at 60 fps, 2880×2304) | `b6/case-b-drive-1201f-60fps.mp4` |
| B6 stability | while moving ~4000–4200 of 92160 cells change per step (cars, beams); during the stop 0 cells change between steps 780/800/850/900 and the next. The earlier "no flicker" reading came from a half-size crop and was wrong: at 1:1 the leader had A-B-A glyph flicker on 20.3 cells a step (max 34) in the left turn (R14-1). R15 measures 1.8 (max 7); numbers in "R15" below | `b6/consecutive-f00400-f00403-crop.png` (pre-R15), `r15/*-turn-f00400-f00405-strip.png` |

Opened and checked by eye: steps 0, 420, 960 and 1200 stills, the B3 crop and the
consecutive strip. Both cars read as vehicles while turning (cab, bed, wheels, tail
lights, lit lamp pool ahead); the pod is partly behind the tree at step 420, which is
intended (B4 occluders on the camera side of the first leg).

## R15: turn flicker, framing, readability (R14-1/2/3), scene data only
Branch `wt/vq-caseb2` from `b17badb`. Files: `assets/models/gen/vehicles.py` →
`vehicles.json`, `assets/scenes/gen/case_b.py` → `case-b-*.json`. No core change.

- **Cause of the turn flicker (R14-1).** Thin parts were a small share. Tried on the
  left turn (steps 340–460, leader A-B-A cells/step): drop every thin part 32 → 17;
  thicken them 32 → 32; one glyph per car surface 32 → 1.6. A surface ramp of
  several glyphs picks one by tone plus an anchored mark threshold; as the car turns
  1°/step its tone moves a little each step, so cells near a ramp level blink A-B-A.
- **Fix.** Every car surface has a one-glyph ramp; shade comes from colour (dark →
  lit). Each part has its own glyph (sides `=`, pod lower `%`, hood `/`, roof `#`,
  dome `o`, stripe `~`, glass `|`, tyres `O`, hubs `*`, arches `(`, chrome `-`,
  grille `H`, rack `!`, trim `:`). Thin parts were thickened to ≥ ~0.1 (belt,
  bumpers, pillars, windscreen, rack, lamps, tail lamps, handles); the sub-cell roof
  rim and door seams were removed.
- **Framing (R14-2).** `tools/cb_fit.py` fits the fixed camera to every step's car
  boxes plus the area 1–7.5 ahead of each car: frame 480×256, zoom 17.5, target
  10.56,5.18,1.0. The camera still never follows.
- **Readability (R14-3).** Car paints, glass, tyres, arches, chrome lighter, own
  light 0.3–0.5; ambient 0.32 → 0.4, moon 1.1 → 1.3. Lower left: two lamp posts
  with warm pools, a bench, a bush; three more pines upper left. Their lights come
  after the moon and the four headlamps, so light indices 0–4 are unchanged.
- **Unchanged.** Follow script, routes, limits: the controller's target script is
  byte-identical to `case-b-drive.targets.txt` (so C++/Python replays keep it).

Measured on real CharacterFrames (`tools/cb_motion.py`, every step, via the C ABI;
`r15/before-motion.txt`, `r15/after-motion.txt`):

| Phase | Leader A-B-A/step before | after | Companion before | after |
|---|---|---|---|---|
| forward | 11.1 (max 20) | 0.1 (max 2) | 14.2 (25) | 0.4 (3) |
| turn left 90 | 20.3 (34) | 1.8 (7) | 9.6 (19) | 0.2 (2) |
| forward 2 | 17.5 (28) | 0.2 (4) | 14.3 (30) | 0.7 (4) |
| turn right 45 | 17.2 (29) | 2.1 (7) | 15.5 (22) | 0.4 (3) |
| stop | 0 | 0 | 0 | 0 |
| restart | 12.7 (46) | 0.0 (0) | 9.3 (28) | 0.4 (5) |

| Framing | before | after |
|---|---|---|
| min car margin to frame edge | 3 cells (step 1154) | 7 cells (step 0) |
| min headlamp-pool margin (every 10 steps, fg Δ ≥ 30 vs lamps off) | 0 cells (step 1090, cut off) | 19 cells (step 1160) |
| car cells (leader, turn) | ~874 of 92160 | ~1221 of 122880 |

Car share of the frame stays ~1 %: the frozen route spans ~25 × 28 world units
across the screen, so the cars cannot be larger without a shorter route.

B4 numbers (`r15/b4-stats.txt`) equal the earlier ones: trail min 6.000, centre
min 5.026, rover 60.000°/s, pod 60.014°/s, pod speed 3.5, 4 mode switches, settled 30
steps after the stop. Determinism: two controller runs give identical target scripts
and state CSVs; the frame dump run's script is identical too.

Opened by eye: `r15/before-turn-f00400-f00405-strip.png` and
`r15/after-turn-f00400-f00405-strip.png` (1:1 cells, steps 400–405), `after-f00400`,
`after-f00720`, `after-f01100` (half size). Both cars stay whole in the turn strip;
the glass band, roof, rack and tail lamps hold their shape step to step. Stills in
`b2/`, `b3/`, `b6/` and `r14-merged/` predate R15 (old camera and materials).

Commands (from the worktree root, `CARGO_TARGET_DIR=$PWD/target`):
```
python3 assets/models/gen/vehicles.py && python3 assets/scenes/gen/case_b.py
cargo build --release -p omni-scene --example case_b_follow -p omni-ffi
cp target/release/libomni_ffi.dylib .local/frozen-ffi.dylib
./target/release/examples/case_b_follow assets/scenes/case-b-drive.json 1200 t.txt \
    --state state.csv --frames .local/after/f --every 1
python3 docs/reports/engine-delivery/case-b/tools/cb_motion.py . .local/frozen-ffi.dylib \
    assets/scenes/case-b-drive.json t.txt assets/scenes/case-b-drive-lamps-off.json
python3 docs/reports/engine-delivery/case-b/tools/cb_strip.py \
    docs/reports/engine-delivery/case-b/tools/glyph-masks.json 215 132 135 60 strip.png \
    .local/after/f/f0040{0,1,2,3,4,5}.ocf
python3 docs/reports/engine-delivery/case-b/tools/cb_fit.py t.txt 480 256 4
```

## Limits
- R15 stills are half size (`sips -Z`), strips 1:1; rasterised from `.ocf` cells with
  `tools/ocf_raster.py` masks, not a window capture. The mp4 was not rerendered.
- The stills and the video are the engine's own `CharacterFrame` cells (glyph, fg, bg,
  dumped by the example as `.ocf`) drawn with glyph coverage masks read back from
  omni-desktop PNG output (`bg + cov·(fg − bg)`). They are not a desktop window capture:
  omni-desktop cannot drive pose targets. All 22 glyphs found in every 20th frame and the lamps-off frames have masks.
  Masks were built from omni-desktop `--dump-png` frames plus `omni-cli render --format json`
  of the same frames.
- Camera pan/zoom/reset were driven by `--input-script`, not OS keys or mouse.
- Performance NOT MEASURED. Only macOS verified.
