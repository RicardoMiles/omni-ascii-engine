# R3 evidence — build 65a8108 (tag demo-vq-2)

Rendered 2026-12-03 22:31:14–22:35:05 UTC (file times) on commit
`65a8108ab99a2ff6728482c1c427307f024d4dbb` by the integrator (chat-17), with
`python3 docs/reports/engine-delivery/r3-evidence/make_evidence.py docs/reports/engine-delivery/r3-evidence/out`
after `cargo build --workspace --release --locked`. Every command and its
output is in `out/commands.log`; parameters are in `out/views.json`.

All images are the desktop's own glyph pixels of the CharacterFrame
(`omni-desktop --dump-png` / `--dump-sequence`), not retouched. Close-ups are
camera-only variants of the shipped scenes (same JSON, `camera.target` and
`camera.zoom` replaced; written to `.local/integ/views/` by the script).
Contact sheets (`*-sheet.png`) are ffmpeg tiles of 12 evenly spaced frames,
scaled to half size; the `.mp4` files encode every frame at 60 fps.

Common settings: grid 240×68, yaw 45°, pitch 35.264°, char_aspect 2,
fixed step 1/60 s, one step per frame. Seeds: lantern-lane 1203,
hill-corner 4401. Stills: 3360×1904 px (logical 1680×952, scale 2,
cell 14×28). Sequences: 1200×680 px, font 8 px.

| File | Scene | Camera | Frame / steps | Viewed | What it shows |
|---|---|---|---|---|---|
| `out/full-lantern-lane.png` | lantern-lane | scene default (target 9.8,6.0,1.8, zoom 20) | frame 120 | yes | full layout: steep-roof house, arched warm windows, terrace with rails, lamps, walker |
| `out/full-hill-corner.png` | hill-corner | default (target 8,7.4,1.8, zoom 18) | 120 | yes | second layout, same libraries: two houses, terrace, pines, lamp pool, walker |
| `out/lamp-on.png` / `lamp-off.png` / `lamp-blocked.png` | lantern-lane / -lamp-off / -lamp-blocked | default | 120 | yes | warm pool round the door lamp present / gone / cut by the blocker |
| `out/close-house.png` | lantern-lane | target 8,12.2,2.0 zoom 42 | 120 | yes | roof courses, arched glowing windows, wall texture |
| `out/close-terrace-crates.png` | lantern-lane | target 13.6,9.4,1.0 zoom 42 | 120 | no (generated, not opened) | terrace rails and crates |
| `out/close-lamp-door.png` | lantern-lane | target 9.6,6.4,1.6 zoom 48 | 120 | no | lamp cage and its light on path/wall |
| `out/close-hill-houses.png` | hill-corner | target 12,10,1.8 zoom 30 | 120 | no | house pair |
| `out/close-character-f1.png` | lantern-lane | target 8,7.65,1.15 zoom 60 | 1 | yes | walker: wide-brim hat, red coat, staff, pack |
| `out/dense-character-close.mp4`, `-sheet.png` | lantern-lane | target 8,6.6,1.15 zoom 60 | 180 frames (3 s), every frame | sheet yes, mp4 not played | gait: legs/arms change pose step to step, hat and staff stay readable |
| `out/dense-lantern-lane.mp4`, `-sheet.png` | lantern-lane | default, then script | 720 frames (12 s), every frame; script `wait 420`, 40× `pan 1,0`, 20× `pan 0,1`, 30× `zoom 1.02`, 30× `zoom 0.98`, `wait 60`, `reset` | sheet yes, mp4 not played | walker loop past lamps with a static camera to frame 420. Correction (R4 F7-1): all pans and zooms land in frame 421 and the reset in frame 481, because the script had no `wait` between commands, so this is not continuous camera motion. `render_truncated` false |
| `bindings-65a8108/` | lantern-lane, hill-corner, spatial-test | parity scenario | 60 steps per stage | logs read | Rust/C++/Python per-cell parity results on this exact build |

Viewing method: PNGs and contact sheets opened as images by the integrator.
The two mp4 files were not played back frame-by-frame by the integrator; the
supervisor's review of continuous motion is still needed (F2/F7).
