# content12: walker churn, faces, hands and legs, lamp post (Case A)

Branch `wt/vq-content12` from content11 `07e20cc`. Only `assets/**` and this
folder change (`assets/models/gen/models.py` and its three JSON outputs, plus the
`character` view frame). Case B files, `crates/**`, Cargo: untouched. Lights stay
12 per Case A scene. Performance NOT MEASURED. macOS only. Single frames and a
7-step / 61-step glyph count; nothing watched in playback.

`before/` = content11 assets (`07e20cc`), `after/` = this branch, same release
build, same views. Numbers: `before-stats.txt`, `after-stats.txt`
(`numbers.sh`, `churn.py`, `fig_stats.py`).

## Numbers

| Measure | content11 | content12 |
|---|---|---|
| Wanderer glyph churn, steps 100-106 (the 27 % measure) | 27.4 % | **18.9 %** |
| same, whole-cell-jump steps (100→101, 104→105) | 57.6 %, 57.2 % | 39.5 %, 43.7 % |
| same, steps 90-150 (longer window) | 22.6 % | 17.1 % |
| Median fg luma lantern-lane / hill-corner | 79.2 / 78.7 | 79.2 / 78.7 (equal) |
| Figure / ring luma, wanderer lantern-lane | 167/154 | 167/156 |
| Figure / ring luma, hill-corner wanderer / lamplighter | 181/158, 188/182 | 181/159, 187/181 |
| Largest same-glyph patch, default zoom: ll wanderer | 15 | **14** |
| same, hill-corner wanderer / lamplighter | 17 / 17 | **21 / 22 (over)** |
| Close-up `character` (frame 60) largest patch | 67 `!` | **105 `X` (over)** |
| Close-up `lamplighter` (frame 121) largest patch | 66 | **105 `i` (over)** |
| Lights per Case A scene | 12 | 12 |

- Churn target met. The cost: the figure's ramps are shorter, so same-glyph
  patches are bigger in hill-corner (21 and 22 vs 17) and in both close-ups (105 vs 67
  and 66). I could not get both numbers inside the limit: every ramp I
  lengthened to split a patch added about 0.5 to 1.5 points of churn, and the
  margin is 0.1. A search over ramps (`/tmp` scripts, not kept) found no point
  with churn ≤ 19 and the old patches.
- Why the walker churns: the walker is drawn on whole cells. On a jump step the
  figure moves one cell, so about 40-57 % of the figure's cells show another
  glyph. Compensated for that shift the figure changes only 12-18 %. The glyph
  comes from light alone (the core band-limits coat texture to nothing at these
  zooms: texture `variation` and `feature` changes gave byte-identical frames),
  so churn falls with fewer ramp levels.
- Roofs/dormers: not touched. No buildings change, so roof/wall numbers of
  content9 stand.

## What changed

- **Ramps (`materials.json`).** Coat, shade panels, sleeves, trousers, boots,
  hat, trim, skin and staff use shorter glyph sets (3 to 6 levels, coat `.:;/xX`).
  The staff now has rows texture so its long line is not one glyph.
- **Head.** Dark `hair` ellipsoid behind and around the head, a lit `cheek` mark on
  each side of the face, the brim shadow band from content11, a calmer face
  surface. In the default views the head reads as a hat, a dark brow row, a lit
  `ooo` face row, hair at the sides.
- **Hands.** New pale `glove` surface on both hands and thumbs, larger
  (0.085 x 0.075 x 0.10 before the 1.2 scale). They show as `OO` beside the sleeves.
- **Legs.** Legs 0.17 apart (was 0.13) and thinner (0.075), so a gap shows between
  them. New `knee` patches (lighter trousers) move with each leg.
- **Lamp post.** The `character` close-up frame goes from 90 to 60. At frame 90
  the door lamp's post ran through the walker. `post_check.py` counts lamp cells
  inside the figure's box for frames 30 to 600 (step 30); frame 60 has none. At
  frame 60 two posts stand beside the walker, not through it (see
  `after/lantern-lane/character-f60.png`).
- **Parts.** Both rigs have 62 of 64 parts. To make room I removed the two back
  folds at ±140°, the two bedroll straps and one button.

## Frames I opened

- `before/lantern-lane/character-f60.png`, `after/lantern-lane/character-f60.png`: after, the legs are two separate
  columns with a gap and knees, hands show as `OO`, the posts are beside the figure. The coat is still wide `X`/`x` rows, with a lilac `ii` panel; it is not the
  old single `{` field but it is a field.
- `before/hill-corner/lamplighter-f121.png`, `after/hill-corner/lamplighter-f121.png`: after, a blue `i` panel fills the lower left of the skirt
  (the 21 and 22 patches); legs and boots separate; hands visible; dark hair block under the brim.
- `after/hill-corner/full-f121.png` and `after/lantern-lane/full-f121.png`:
  both figures keep two legs and a clear hat/coat split at default zoom.

## Limits

- The face is still a small `e` / `o` area; at default zoom it is 2 rows.
- The coat and the shade panel are large fields in close-up (patch 105).
- Churn is a glyph count. I did not watch playback, so how it looks in motion
  is UNVERIFIED.
- Roofs and dormers (item 5) not done.
