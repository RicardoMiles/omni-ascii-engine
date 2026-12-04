# R7 content: before / after (frame 121, frame 90 for close-ups)

Before = main a23e941 assets (`git archive a23e941 assets` → /tmp/bassets). After = wt/vq-content3.
Same views files, cameras, seeds and steps except the terrace view (reframed, see below).
Release build, `omni-desktop` frame export, cell 6×12 px, 240×96 (full/house/terrace/square/houses), 120×60 (character/lamplighter). Raw renders, no cropping or retouching. JSON debug dumps over 100 kB removed for size; the .txt character frames are kept.

```
cargo build -j 4 --release -p omni-desktop -p omni-cli
python3 assets/models/gen/models.py && python3 assets/scenes/gen/scenes.py
E=$PWD/docs/reports/visual-quality-prototype/frames/r7-content
python3 assets/scenes/views/render.py /tmp/bassets/assets/scenes/views/<scene>.views.json $E/before/<scene> 121
python3 assets/scenes/views/render.py assets/scenes/views/<scene>.views.json $E/after/<scene> 121
```

| R6 ask | Asset change | Before → after (opened and checked) |
|---|---|---|
| Hats read as black holes (R6-4) | New `hat-rim` surface (pale `#e8e0c0`, `-=~`) on a split brim; felt/brown hats get brighter ramps `-=#`; every surface without an explicit `bg` gets `bg = lit × 0.15` (grass 0.12) | hill-corner/square, lamplighter: the dark discs become crowns with a lit rim, standing out against the warm pool and the dark ground |
| Uniform roof `v^A~` field | `roof-slate` uses `rows(0.42)`; eave fascia board; new `steep-house-roof` twin asset with six battens, two course lines and a gabled dormer with an arched window | lantern-lane/house, full; hill-corner/houses, square: the slopes show vertical battens, course rows, the eave line and the dormer |
| Windows read as rectangles | `arched_opening` adds a proud `arch-stone` surround (box + disc, carved), thinner mullion/transom | house/square: the windows show stone surrounds with round heads; at 240×96 the arch still reads only a few cells high |
| Long flat path/ground runs | `edged_path()` stone curbs on path-door, path-lane and the square; `patches()` dirt patches and flagstones | full/terrace: curbs edge the paths; scattered patches break up the grass without noise |
| terrace cuts the walker; black margins | Terrace view target [9.9,6.7,1.3], zoom 27 (was [10.4,7.6,1.2], 34); ground slab half-size 20×20, world bounds (-14,-14,-1)–(30,30,10) | terrace: walker fully in frame including the feet; both full views: ground reaches the frame edges with no black diamond corners |
| Frame too dark | Ambient `#4e66b4` 0.20→0.24, moon 0.95, bg fill above | full views a little brighter; mood stays cold and dark, warm lamp pools still the focus (0.27/1.1 tried first and rejected as too bright) |

v1 scenes unchanged. The hill-corner black wedge (R5) is still gone in after/hill-corner/full.

Limits: one frame per view, no motion sequence re-recorded for this item. Thin parts, coat texture and vertical pan are core work (chat-20) and are not addressed here. Arches are small at full-view zoom. Performance NOT MEASURED.
