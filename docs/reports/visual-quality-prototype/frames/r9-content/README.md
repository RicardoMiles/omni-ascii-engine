# R9 content (R8 review): before / after

Before = main 510b49e assets (`git archive 510b49e assets` → /tmp/bassets4). After = wt/vq-content4.
Same views files, cameras, seeds and steps, except the hill-corner default camera and `houses` view (re-framed for the moved houses, see below).
Release build, `omni-desktop` frame export, cell 6×12 px, 240×96 (full/house/terrace/square/houses/lamp-door), 120×60 (character/lamplighter). Frame 121, close-ups 90. Raw renders, no cropping or retouching. JSON dumps over 100 kB removed for size; .txt character frames kept.

```
cargo build -j 4 --release -p omni-desktop -p omni-cli
python3 assets/models/gen/models.py && python3 assets/scenes/gen/scenes.py
E=$PWD/docs/reports/visual-quality-prototype/frames/r9-content
python3 assets/scenes/views/render.py /tmp/bassets4/assets/scenes/views/<scene>.views.json $E/before/<scene> 121
python3 assets/scenes/views/render.py assets/scenes/views/<scene>.views.json $E/after/<scene> 121
```

| R8 ask | Asset change | Before → after (opened and checked) |
|---|---|---|
| R8-2 hats are plates, no head | Brim radius 0.47 → 0.28 (felt top 0.36 → 0.21), crown smaller, hat raised 0.08; head taller (z radius 0.21) with a forward `face` plate, nose and chin; `skin` gets emissive 0.2 and a new brighter `face` surface emissive 0.32 (warm, as if lit by the lantern) | character, square: a lit `oeee` face now shows under the brim, and the brim is about head width plus a rim. lamplighter (seen from behind): the back of the head shows as a skin band between hat and scarf. Default frames: a small pale head shows on each figure |
| R8-3 hill-corner roofs merge | house-a (6,11) → (5.4,12); house-b (11.1,5.9) → (13.4,4.4); the tree stands in the gap; default camera zoom 15.5 → 13.0, target (8.5,7.3,2.6) | full: two separate roofs with a ~35-column gap. House cells **40.2 % → 29.0 %** (object ids in full.json). The outer gable ends are cut by ~6 columns |
| R8-3 lantern-lane roof | `steep-house-roof`: two dormers at x = ±1.45 instead of one, battens re-spaced; raised chimney cap over a glowing `chimney_glow` slit | house, full: two lit dormers split the slope into three fields; a small warm glow shows at the chimney top. House share is unchanged at 26.9 % (the house is the same size) |
| Windows as arches | Straight part of windows 1.05 → 0.8, door 1.5 → 1.25, so the round head is a larger share; the head ring is wider and uses a new pale `arch-ring` surface (emissive 0.18); keystones over both front windows, the door and the side window | house, square: an `nnn` ring curves over each window. At default zoom the arch is still only a few cells high |
| R8-6 faint door/west lamp pools | Low unshadowed `<lamp>-pool` light (z 1.2, radius 3.6, intensity 1.6 door / 2.0 west) next to each lamp; worn-earth `dirt` patches under both lamps | lamp-door, character, full: a warm patch on the path and the ground beside the door lamp, and under the west lamp; the rest of the frame stays cold and dark |

Also: lantern-lane is at the 8-light cap, so the house side window keeps its glow but loses its spill light. `lantern-lane-lamp-off` turns off `lamp-door-pool` with `lamp-door`; the content test `lamp_variants_differ_only_where_intended` now allows that pair. v1 scenes unchanged.

Limits: one frame per view; no motion sequence re-recorded. Walker shadow alignment is core work (chat-20). The `houses` view (zoom 11.7) leaves dark margins above and below the houses. Characters at default zoom are still ~1 % of the frame. Performance NOT MEASURED.
