# Case B content draft (B1): vehicles and a static scene

Branch `wt/vq-content7`, base main `42f1eba`. Only `assets/**` changed, plus
this folder. Case A scenes, models and tests are unchanged. Frames are single
steps from the release build on the macOS dev machine. Large `*.json` frame
dumps were deleted; `.png` and `.txt` are kept. Performance NOT MEASURED.

Status: B1 draft only. Motion, attached lights and following are not built
(B2, B3, B5 and B6 are NOT IMPLEMENTED).

## Files

| Path | What |
|---|---|
| `assets/models/gen/vehicles.py` → `assets/models/vehicles.json` | `rover` (leader), `pod` (companion), `firefly` |
| `assets/scenes/gen/case_b.py` → `assets/scenes/case-b-static.json` | static scene, seed 1204 |
| `assets/scenes/views/case-b-static.views.json` | full view plus six close views |

## Commands

```sh
cargo build -j 4 --release -p omni-desktop -p omni-cli
python3 assets/models/gen/vehicles.py
python3 assets/scenes/gen/case_b.py
python3 assets/scenes/views/render.py assets/scenes/views/case-b-static.views.json docs/reports/engine-delivery/case-b/content 1
```

`full-lamps-off-f1.png` uses the same scene with every light except the moon
disabled (a temporary copy, not committed).

## Views (step 1, camera yaw 45, pitch 35.264)

| View | Target | Zoom | Grid |
|---|---|---|---|
| full, full-lamps-off | [6.0, 6.0, 0.9] | 14 | 240x96 |
| rover-front / -oblique / -side | vehicle centre, z 0.95 | 22 | 120x60 |
| pod-front / -oblique / -side | vehicle centre, z 0.95 | 22 | 120x60 |

Headings use `visual.yaw_deg`, which the schema already supports. A vehicle faces +X at yaw 0.

| Heading | Yaw | What the camera sees |
|---|---|---|
| front | 225 | front |
| oblique | 180 | front and right side |
| side | 315 | right side |

## Vehicles

| | `rover` (leader) | `pod` (companion) |
|---|---|---|
| Size L × W × H | 4.4 × 2.0 × 2.05 | 3.3 × 1.8 × 2.15 |
| Paint | amber, pale side stripe | cream over mint |
| Roof | flat, roof rack | dome |
| Headlamps | square | round |
| Extra | — | spare wheel on the tail |
| Parts | 46 | 44 |

Each vehicle has these parts:
- body with a rounded nose and tail;
- hood sloping to the nose;
- glass cabin with A, B and C pillars and a raked windscreen;
- belt line, front and rear bumpers, front plate, grille;
- four tyres with hubs and dark arch flares;
- door seams, handles and mirrors;
- headlamp housings with emissive lenses, red tail lamps.

Glyph groups (the brightest glyph of each surface):

| Surface kind | Glyph | Pattern |
|---|---|---|
| Body sides | `=` | horizontal courses |
| Hood | `/` | diagonal |
| Roof | `#` | dense |
| Glass | `\|` | vertical strands, faint own light |
| Tyres | `O` | |
| Chrome | `_` `=` | |
| Grille | `-` | rows |
| Headlamp | `O` | emissive |

## What I saw in the frames

- In the full view, all six vehicles read as vehicles at the default zoom.
- **Front views:** windscreen band, hood marks, lamps and bumper.
- **Oblique views:** nose with lamps, hood, side glass, wheels and red tail lamps.
- **Side views:** wheels, window band, rack or dome, and the bumpers.
- The pod is clearly a different vehicle from the rover: shorter, two-tone, domed.
- The crates and barrel sit in front of the back track and hide the rear of `rover-side`. The crate's depth order is correct.
- **Weak:**
  - Roofs fill much of each car from this pitch.
  - The pod's cream reads grey-blue under the green ambient light.
  - Headlamp pools are faint on the dark grass (compare `full-f1.png` with `full-lamps-off-f1.png`).

## Lights

Seven lights: the moon, plus one point light 1.2 ahead of each vehicle's nose at z 0.35 (intensity 4.5, radius 3.2). The cap is 8 lights.

## Schema and API needs for the freeze

1. **Runtime yaw for non-rigged assets.** `visual.yaw_deg` is fixed at load. The simulation turns an entity to its move direction only for assets with a `walk` (`simulation.rs` `update_poses`). It snaps at once, with no turn-rate limit. Vehicles need a public set-pose call (position + yaw) in Rust and the C ABI, or motion that turns any visual, with a turn-rate limit.
2. **Collision box for a turning vehicle.** The entity box is axis-aligned and fixed. A 4.4 × 2.0 car turned 45° needs a 4.5 × 4.5 box. It must be recomputed from yaw, or be a turned box, so following and blocking do not use stale bounds (B4).
3. **Light attachment.** Lights hold a world position only. They need a parent entity and a local offset (and a direction, below), updated with the entity's pose each step.
4. **Directional headlamp.** A point light lights all round it: the car's own nose and the ground beside and behind. A spot light with a local direction and inner/outer cone angles is needed for a beam pool ahead (B3).
5. **Light budget.** Two headlamps per vehicle plus the moon is 5 of 8 lights for one leader and one companion. More vehicles or a tail glow will hit the cap.
6. Optional, content side: a ground surface that shows warm light more strongly than `grass-ground`, so pools read on the dark green.

Not checked: motion, turning, live window input.
