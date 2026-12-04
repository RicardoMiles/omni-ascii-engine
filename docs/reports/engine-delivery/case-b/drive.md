# Case B drive and follow: B2 / B3 / B4 / B6 evidence (content10)

Branch `wt/vq-content10`, base `45a4d71` (Case B freeze N4, ADR 0007).
Performance: NOT MEASURED (this round measures no cost).

## What runs
| Part | Path |
|---|---|
| v3 scene (rover leader, pod companion, 4 mounted spot headlamps + moon = 5 lights) | `assets/scenes/case-b-drive.json` |
| same scene with the 4 headlamps removed (B3 control) | `assets/scenes/case-b-drive-lamps-off.json` |
| generator for both (and the unchanged `case-b-static.json`) | `assets/scenes/gen/case_b.py` |
| views (`full` at the start poses) | `assets/scenes/views/case-b-drive.views.json` |
| Rust follow controller, writes the target script | `examples/case_b_follow.rs` |
| target script (frozen format, for C++/Python replay) | `case-b-drive.targets.txt` |
| per-step state, B4 numbers | `b4/state.csv`, `b4/b4-stats.txt`, `tools/b4_stats.py` |
| `.ocf` → PNG/raw rasteriser, glyph masks | `tools/ocf_raster.py`, `tools/glyph-masks.json` |

Scene: version 3, seed 1205, world (-30,-30,-1)..(46,46,10), frame 480×192,
fixed oblique camera (yaw 45, pitch 35.264, zoom 15, target 5.9,5.3,1.0).
Run: 1200 fixed steps of 1/60 s (20 s). The camera never follows the cars.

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
| B6 stability | while moving ~4000–4200 of 92160 cells change per step (cars, beams); during the stop 0 cells change between steps 780/800/850/900 and the next; 4 consecutive frames during the first turn show no flicker | `b6/consecutive-f00400-f00403-crop.png` |

Opened and checked by eye: steps 0, 420, 960 and 1200 stills, the B3 crop and the
consecutive strip. Both cars read as vehicles while turning (cab, bed, wheels, tail
lights, lit lamp pool ahead); the pod is partly behind the tree at step 420, which is
intended (B4 occluders on the camera side of the first leg).

## Limits
- The stills and the video are the engine's own `CharacterFrame` cells (glyph, fg, bg,
  dumped by the example as `.ocf`) drawn with glyph coverage masks read back from
  omni-desktop PNG output (`bg + cov·(fg − bg)`). They are not a desktop window capture:
  omni-desktop cannot drive pose targets. All 22 glyphs found in every 20th frame and the lamps-off frames have masks.
  Masks were built from omni-desktop `--dump-png` frames plus `omni-cli render --format json`
  of the same frames.
- Camera pan/zoom/reset were driven by `--input-script`, not OS keys or mouse.
- Performance NOT MEASURED. Only macOS verified.
