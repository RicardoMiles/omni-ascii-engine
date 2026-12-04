# R3 content retune after core2 — frame evidence

Content worker (wt/vq-content). Build: release, base main 4581635 (core2:
bulb-radius lights, `1 - e^-3L` tone curve, warm spill) plus this branch's
asset/scene commit. Platform: macOS (this machine). Performance NOT
MEASURED (user decision). All images are unedited engine output.

## What changed (assets/scenes only; no core files)
- Ambient: `#5a6ea8` 0.62 → `#4e66b4` 0.22 in both layouts (the new tone
  curve maps 0.62 to most of the ramp; ground read bright green).
- Lamps: intensity 4.5/radius 8.5 → 1.8/6.5; terrace lamp 1.4/5.5;
  hill-corner square lamp 2.0. Window spill lights 1.8/3.6 → 1.0/3.0.
- Ground grass `lit` `#5a8a42` → `#40603c`, `dark` `#06100a` → `#050a08`.
- Removed the lantern-lane `yard` dirt slab (read as a flat brown diamond).

## Files
| Path | What | Command |
|---|---|---|
| `before/lantern-lane-f121.png` `.txt` | main 4581635 assets, frame 121 (2.0 s) | `omni-desktop <main>/assets/scenes/lantern-lane.json --dump-sequence DIR --frames 121 --every 120 --font-px 10` |
| `before/hill-corner-f241.png` `.txt` | main 4581635 assets, frame 241 (4.0 s) | same with `hill-corner.json --frames 241 --every 240` |
| `after/lantern-lane-f121.*`, `after/hill-corner-f241.*` | retuned assets, same frames/cameras | same commands on this branch |
| `after/lantern-lane-lamp-off-f121.*`, `after/lantern-lane-lamp-blocked-f121.*` | door lamp off / blocked by a crate stack, same camera and frame | same command on the variant scenes |
| `lantern-lane-10s-every5/` | default camera, 600 fixed steps (10 s), every 5th frame as text + `sequence.json` | `omni-cli sequence assets/scenes/lantern-lane.json --out-dir DIR --frames 600 --every 5` |
| `lantern-lane-walker-closeup-10s/` | every frame for 10 s, camera follows the wanderer, zoom 30, 72×34 | `omni-cli sequence assets/scenes/lantern-lane.json --out-dir DIR --frames 600 --every 1 --follow wanderer --zoom 30 --grid 72x34` |
| `hill-corner-10s-every10/` | second layout, default camera, 10 s, every 10th frame | `omni-cli sequence assets/scenes/hill-corner.json --out-dir DIR --frames 600 --every 10` |

Grids: scene default 240×68 (`char_aspect` 2), PNG 1440×816 px at 6×12 px
cells. Seeds: lantern-lane 1203, hill-corner 4401. Camera: yaw 45°, pitch
35.264°, zoom 20 (lantern-lane) / 18 (hill-corner); targets in the scene files.

## What was seen (viewed PNGs and text sequences)
- Before: much brighter after core2; warm spill shows, but the whole ground
  is bright green and the night mood is gone.
- After (lantern-lane): cold, dark blue-green ground and roof; warm focus on
  the arched windows, the door-lamp pool on the path, and the lane lamp.
  The wanderer reads at the default view: olive wide-brim hat, skin face,
  red coat, staff, boots.
- Lamp off: the path pool and the warm light on the door are gone; window
  glow stays. Lamp blocked: the crate stack next to the lamp leaves the door
  and the wall behind it dark while the pool on the open side remains.
- Hill-corner: same libraries, both houses (one turned 90°) with large warm
  windows, a lamp pool on the square, the wanderer on its own loop.
- Close-up sequence: legs and boots alternate, the staff swings with the
  right arm, the hat brim stays a stable band; the figure turns at each
  waypoint. No texture swimming seen on the walker (object-anchored).

## Limits (honest)
- In the darkest parts of hill-corner the walker's unlit side breaks into
  sparse glyphs; it reads best inside lamp pools.
- The terrace and trees sit near ambient and read mostly as silhouettes.
- At the default view the face is a few cells; detail needs the close-up.
- A switched-off lamp's glass still glows: the glass surface is emissive in
  the shared asset and nothing links it to the PointLight's `enabled`.
  The off variant differs only in the light (spill gone, glass unchanged).
- Desktop PNGs come from `--dump-sequence` (headless glyph raster), not an
  OS window capture; real keyboard/mouse is not covered here.
