# R5 core: thin-part coverage, walker texture stability, hill-corner wedge

Branch `wt/vq-core3`, base `b52060c`. Scenes and assets are main's, unchanged.
"before" = binaries built from `b52060c`; "after" = this branch. macOS, Apple
M-series, rustc 1.95.0. No performance measurement.

## 1. Zoom popping of thin parts (lamp cage bars)
Command, per build:
```sh
python3 zoom_pop.py <omni-cli> assets/scenes/lantern-lane.json 6 9.6,6.4,2.4 40 16 zoom-<before|after>
```
16 frames, zoom 40 × 1.02^k (the demo's per-frame zoom step), target the
door lamp, 120 steps; crops of the lamp object in `zoom-before/` and
`zoom-after/` (`.` = other object behind, ` ` = empty).

What I read in the crops: before, the outer cage bars next to the glass blink
out between neighbouring zoom steps (columns `.!.@@@…@.!.` at k = 6, 7, then
back). After, they stay drawn at every step. The two glass panels stay split
by the middle bars in all 16 frames, before and after.
Count of `.` holes inside the glass rows, summed over the 16 frames: before
178, after 53 (the rest are the real gap beside the cage at the crop edge).
The script's count/zoom² number barely moves (2.37% → 2.45% mean step), so
it does not capture this; the crops do.

## 2. Walker texture boil, static camera
```sh
python3 walker_churn.py <omni-cli> assets/scenes/lantern-lane.json 35 101 160            # scene camera, zoom 20
python3 walker_churn.py <omni-cli> assets/scenes/lantern-lane.json 35 101 160 60 8.0,6.6,1.15
```
| view | before raw | after raw | before, walker motion removed | after, walker motion removed |
|---|---|---|---|---|
| scene camera (zoom 20) | 64.9 / 247 cells (26.3%) | 48.1 / 243 (19.8%) | 26.2% | 19.8% |
| close-up zoom 60 | 486 / 1780 (27.3%) | 395 / 1780 (22.2%) | 17.1% | 11.1% |

"Walker motion removed" = fewest changes over whole-cell shifts of the
previous frame (dx, dy in -3..3).
A diagnostic run at the scene camera (not committed) split the before-fix
changes: about 9% of walker cells change part (limb swing), about 12% change
light by more than 0.1 (lamp falloff and limb self-shadow as the walker
moves), and about 12% change glyph at fixed light (texture). The fix removes
most of the texture share. The light share is real lighting and stays.

## 3. Hill-corner black wedge (rows ~1600–1900 px of the 3360×1904 dump)
Not a core bug. The wedge is the `pine-2` cone (around (3.2, 2.7)) standing
between the camera and the lit lamp square. Its camera-facing side faces away
from `lamp-square`, so it gets ambient only (irradiance (0.067, 0.088, 0.155)
at sampled cells). With the dark foliage material it draws as a near-black
silhouette against the lit square. Content options: move or remove pine-2,
lighten its material's `dark`, or add a fill light on the camera side.

## Frames
`before/` and `after/`: desktop `--dump-png --after-frames 120` of
lantern-lane and hill-corner at the scene camera (3360×1904). I opened both.
After looks like before at this zoom, with slightly calmer coat and roof
texture and thin grass blades kept.
