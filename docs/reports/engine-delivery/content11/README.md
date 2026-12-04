# content11: Case A coat fields and figure volume (after core7)

Branch `wt/vq-content11`: `16e1568` plus a merge of core7 `29561f4` (all
lights per hit, mounted lights skip their parent in shadow tests). Only
`assets/**` and this folder change. Case B scenes, vehicles, buildings and
the v1 scenes are untouched. Performance NOT MEASURED. macOS only.

`before/` is the merged branch before any asset change (same build as
`after/`). Both come from `render_all.sh`:

```sh
cargo build --release -p omni-cli -p omni-desktop
sh docs/reports/engine-delivery/content11/render_all.sh docs/reports/engine-delivery/content11/after
```

It renders every named view of `lantern-lane` and `hill-corner` (PNG +
text; JSON kept for the close-ups only, the rest is reproducible) and the
tick-120 full frames for `fig_stats.py`. Raw output: `before-stats.txt`,
`after-stats.txt`.

## Numbers

Patch = largest 4-connected area of one glyph inside the figure. Run =
longest horizontal run of one glyph. Luma = median fg luma; ring = cells
within 3 of the figure (the R13 review's formula).

| Frame | Figure | Patch before → after | Run before → after | Top glyph share | Figure / ring luma before → after |
|---|---|---|---|---|---|
| lantern-lane t120 (default zoom) | wanderer | 45 `{` → **15** `+` | 12 `=` → 8 `-` | 19 % `{` → 11 % `\|` | 169/161 → **167/154** |
| hill-corner t120 (default zoom) | wanderer | 48 `{` → **17** `\|` | 12 `{` → 6 `+` | 28 % `{` → 14 % `\|` | 217/184 → 181/158 |
| hill-corner t120 (default zoom) | lamplighter | 72 `{` → **17** `X` | 13 `{` → 7 `~` | 28 % `{` → 15 % `\|` | 223/204 → 188/182 |
| lantern-lane `character` close-up | wanderer | 146 `\|` → 51 `+` (sleeve) | 20 `#` → 12 `~` | 16 % `)` → 11 % `+` | 168/168 → 167/155 |
| hill-corner `lamplighter` close-up | lamplighter | 232 `{` → 66 `\|` (shade panel) | 27 `{` → 17 `~` | 25 % `{` → 15 % `+` | 225/198 → 187/181 |

| Frame median fg luma | content9 | after |
|---|---|---|
| lantern-lane | 79.0 | **79.2** |
| hill-corner | 78.6 | **78.7** |

- Figure/ring margins: lantern-lane wanderer +13 (was +8), hill-corner wanderer +23 (was +33), lamplighter +6 (was +19). Every figure is still brighter than the ground round it.
- Figure luma itself is lower in hill-corner (217–223 → 181–188). Before, the coats sat at the clipped top of the ramp, which made them bright but filled them with one glyph. Lowering the fill light is what brings the glyphs back.
- Lights: 12 in each Case A scene (unchanged count). Roofs: buildings are unchanged, so content9's roof/wall numbers still hold.
- Case B: `case-b-static` and `case-b-drive` at step 30 render byte-identical to the 16e1568 assets.

## What changed and why

- **Why the coats were bracket fields.** Fills at 2.8, plus the lamps and the 0.42 ambient, pushed coat light past the top of the tone curve. So most cells took the last ramp glyph `{`. The glyph comes from light only, not from the colour.
- **Light (`scenes.py`):**
  - The `fill()` rim/fill lights go from 2.8 to 1.3, so the side away from the light now drops down the ramp. This is the lit/shadow side that gives the figure volume.
  - Ambient goes 0.42 → 0.45 to keep the frame medians at content9 levels.
- **Coat material (`models.py`):**
  - New ramp `.,:;!(/x)X(/xX`, so the top levels mix strokes.
  - Variation is 0.45 (was 0.35) and feature 0.09. The core band-limits texture finer than about 2.5 cells, so at these zooms the strand texture is filtered flat. A variation of 0.45 and one of 0.6 gave byte-identical frames. The glyph mix comes from the ramp and the core's contour threshold.
  - `dark` and `lit` are lighter, so brightness comes from colour while the glyph sits mid-ramp. The same changes apply to `coat-blue`.
- **Coat zones** (new `coat[-blue]-shade`, `coat[-blue]-seam` and `button`):
  - darker side folds (±85°) and back pleats (±165°);
  - a darker centre-back tail;
  - side seams (±112°);
  - hip pockets (flap and mouth);
  - a collar;
  - a wider belt with a buckle;
  - three buttons.
- **Volume:**
  - The torso is narrower across (y 0.25 → 0.22), so the shoulder caps round out over the arms and a gap shows by each sleeve.
  - The face has less self-glow (0.32 → 0.22) and a darker `skin-shade` brim-shadow band across the brow.
- **Other large single-glyph areas found by the numbers:**
  - hem/front edge (`coat-trim`), a 27-cell `=` run;
  - hat brim (`hat-rim`) and crown (`hat-felt`, `hat-brown`);
  - pack (`canvas`, now with two leather straps);
  - sleeves (the `)`/`(` columns);
  - trousers, boots, staff.
  
  Each now has a mixed ramp and more variation.

## Frames I opened

- `before/hill-corner/lamplighter-f121.png`: the back of the coat is one light-blue `{`/`)` field.
- `after/hill-corner/lamplighter-f121.png`: the back splits into a darker `i|` side panel, the `X/x` centre, seams and the shade tail. The pack reads as a strapped roll.
- `before/lantern-lane/character-f90.png` and `after/lantern-lane/character-f90.png`: the red coat goes from `{()` fields to `/xX` strokes with a dark side panel and pocket lines. The left sleeve is now a `+=` column.
- `after/hill-corner/full-f121.png` and `after/lantern-lane/full-f121.png`: at default zoom both figures show hat, coat panels, belt and two legs. They are lighter than the square or path round them.

## Limits

- The face is still a broad `e`/`o` area in the close-ups. The brim-shadow band shows only as a thin dark row, so the face reads flatter than the coat.
- In the close-ups the largest patches are a sleeve column (51) and a shade panel (66). These are panel-sized, not coat-sized.
- **Glyph churn on the walking wanderer went up** (`churn.txt`, lantern-lane steps 100–106, same build). The mean share of figure cells whose glyph changes per step went from 19.1 % to 27.4 %. Steps with a whole-cell jump: 40 % → 57 %. Other steps: 7–10 % → 11–14 %. A mixed ramp turns more glyphs when the pose shifts. This was not watched in playback.
- Reference comparison: the F2 verdict is not mine to give.
