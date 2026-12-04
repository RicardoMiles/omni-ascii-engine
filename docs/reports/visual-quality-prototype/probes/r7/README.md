# R7 core: thin-part width, walker stability, vertical pan

Branch `wt/vq-core4`, base `a23e941`, core commit `ae3ed52`. Scenes and
assets are main's, unchanged. "before" = release binaries built from
`a23e941`; "after" = this branch. macOS, Apple M-series, rustc 1.95.0. No
performance measurement.

## R6-1: thin parts widening under slow zoom
```sh
python3 thin_width.py <omni-cli> assets/scenes/lantern-lane.json 9 7.32,6.32,1.3 30 1.005 13 120x60 zoom-<before|after>
```
Door lamp (entity 9), the review's view. The script compares rows that are a
straight run of the object in both frames, mapped through the zoom.

| run | before: largest width change | before: steps ≥ 2 cells | after: largest | after: steps ≥ 2 |
|---|---|---|---|---|
| zoom 30 × 1.005, 13 steps | 2 | 15 | 1 | 0 |
| zoom 30 × 1.01, 25 steps | 2 | 21 | 1 | 0 |
| zoom 12 × 1.01, 40 steps | 2 | 3 | 1 | 0 |

In the crops (`zoom-before/k00.txt`, `k01.txt`), the post goes `||` →
`|||I`. After the fix it stays `||I` (3 cells, its real width at zoom 30).
The outer cage bars and the two middle bars are drawn in all 13 after
frames.

## R6-2: walker coat and lantern
```sh
python3 ../r5/walker_churn.py <omni-cli> assets/scenes/lantern-lane.json 29 101 130
```
| | before | after |
|---|---|---|
| walker glyph changes / frame (raw) | 48.8 / 258 (18.9 %) | 45.1 / 256 (17.7 %) |
| after the best whole-cell shift | 48.8 (18.9 %) | 19.5 (7.6 %) |
| red-coat cells, median per frame (review method, Rust scratch run) | 17.6 % | 7.1 % |

After the fix, the figure steps by whole cells: between steps its glyphs
hold. On a step frame the raw count is high, because the whole figure moved
one cell; the shift-compensated count is low.

`before/walker-z20-t10{1..4}.txt` and `after/…` are the frames
(`omni-cli render --steps t --grid 60x30 --zoom 20 --target 8.0,6.6,1.15`).
I read them:
- before: the coat reads `xXxx` → `xxxx` → `+xxxx` and the lantern
  `00000` → `00|00` from tick to tick;
- after: from tick 102 to 103 the coat `!+xxxxs~~` and the lantern
  `II|0|` are the same glyphs, one column apart.

Diagnosis, from runs on a /tmp copy of the assets (not committed):
- With coat texture variation 0, churn was unchanged.
- With shadows off, churn dropped about 4 points.
- So most churn was sub-cell motion resampling the coat, not texture
  frequency.
- The coat texture was already limb-local (rest-pose part coordinates).
- The fix snaps rigged figures to whole cells in the screen plane, for
  drawing only.
- Facet-quantised normals and a facing normal for thin parts were also
  tried. Neither changed the numbers, so they were removed.
- The lantern is a compact part now, not a thin one (no schema field), so
  majority coverage draws its outline.

## R6-3: vertical pan sparkle
Unit test `one_row_pan_shifts_world_ground_texture_by_exactly_one_row` (30
pans, `dy = 1`, world-anchored Noise and Strands ground at z = 0). It found
187 changed cells per pan before the fix and 0 after.

On lantern-lane (Rust scratch run, world frozen, 30 × `pan 0,1`, 240×96),
glyph or object changes left after undoing the one-row shift were:
mean 139.3, max 261 before; mean 0.1, max 1 after.

Cause: flat ground cover used `floor(z)` in its blade lattice. A ground face
at z = 0 sits on that plane, so 1e-7 ray rounding flipped blades.

## Frames
`before/` and `after/` hold `lantern-lane.png` and `hill-corner.png`
(desktop `--dump-png --after-frames 120`, 3360×1904). I opened a 1400×900
crop of lantern-lane from each. The scene looks the same; the walker sits
at a slightly different spot because of the snap.
