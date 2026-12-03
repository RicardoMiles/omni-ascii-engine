# R3 core visual repair — before / after (core-visual worker, wt/vq-core2)

Base: `3c98384` (tag `demo-vq-1`). Scenes and assets are main's, unchanged
(`assets/scenes/lantern-lane.json`, `lantern-lane-lamp-off.json`, `hill-corner.json`).
Machine: macOS, Apple M-series, rustc 1.95.0. Default scene camera, frame 120
(120 fixed steps), scene grid; PNGs are the desktop's presented glyph pixels
(3360x1904 px, cell 14x28, scale 2), not retouched. `.txt` are the same frames
from `omni-cli render` (CharacterFrame text).

## Commands (run in the worktree root)
```sh
cargo build --release -p omni-desktop -p omni-cli
for s in lantern-lane lantern-lane-lamp-off hill-corner; do
  ./target/release/omni-desktop assets/scenes/$s.json --dump-png <before|after>/$s.png --after-frames 120
  ./target/release/omni-cli render assets/scenes/$s.json --steps 120 --format text --out <before|after>/$s.txt
  ./target/release/omni-cli render assets/scenes/$s.json --steps 120 --format json --out /tmp/<before|after>-$s.json   # stats below
done
```
"before" = core at 3c98384; "after" = this branch. I viewed every PNG (downscaled to 1600 px wide with `sips -Z 1600` only for viewing; the saved PNGs are full size).

## Numbers from the JSON frames (fg/bg are 0..255 RGB)
- before lantern-lane: fg max-channel p10/p50/p90/p99 = [25, 28, 47, 126]; object cells with bg max-channel > 20: 118; warm fg cells (r > b+30): 812; of 15508 object cells
- after lantern-lane: fg max-channel p10/p50/p90/p99 = [50, 58, 150, 255]; object cells with bg max-channel > 20: 1021; warm fg cells (r > b+30): 4478; of 15508 object cells
- before hill-corner: fg max-channel p10/p50/p90/p99 = [23, 26, 41, 136]; object cells with bg max-channel > 20: 128; warm fg cells (r > b+30): 443; of 13461 object cells
- after hill-corner: fg max-channel p10/p50/p90/p99 = [46, 54, 110, 250]; object cells with bg max-channel > 20: 298; warm fg cells (r > b+30): 2037; of 13461 object cells
- before lantern-lane vs lantern-lane-lamp-off (lamp-door): 0 of 16320 cells differ
- after lantern-lane vs lantern-lane-lamp-off (lamp-door): 5270 of 16320 cells differ

## What I saw
- Before: the whole frame is near black; facades show only the emissive `@` windows; the roof is barely visible; lamp on and lamp off PNGs are byte-identical.
  Cause found: both lamp lights sit inside the lamp-post pole (pole top z 2.6, light z 2.52), so every shadow ray was blocked and the street lamps lit nothing. Only the window lights contributed.
- After, lantern-lane: the timber facade and roof read in warm orange with mid/upper ramp glyphs (`# % H ^ *`); the path stones near the door lamp brighten to `o 0 @` with a warm background pool; lamp off returns the roof and ground to cold dark, and 5270 cells change. Night ground away from lamps moves up its ramp (most common glyph `,` 9151 cells before → `'` 5806 after on the grass ramp ` .,'`";:`), dark blue-green but readable. The lamp pole now casts only a thin shadow.
- After, hill-corner: the window/door clusters glow; nearby ground and path pick up warm pools; the far ground is darker than lantern-lane (fewer lights in that layout), but still readable.
- Ground cover (flat `strands`): calm low-frequency patches with sparse blades instead of per-cell speckle.
- Still weak: background-tinted lamp pools have hard stepped edges where house shadows cut them; hill-corner's walls away from windows stay dim; the walking character is still hard to pick out at the default zoom (content/camera, not this item).
