# core7 — many lights (R13-5)

Item it_2d147c8a, branch `wt/vq-core7` from main 45a4d71. Hardware: the
project's macOS machine. Performance: NOT MEASURED (this round measures no
cost).

## Change

The frozen CUT_FADE smoothstep rule (ADR 0007 / design "Light-cut fade") is
withdrawn by the conductor: with 9 or more equal lights at one place every
kept light gets weight 0 and all direct light vanishes
(`docs/reports/engine-delivery/supervisor-light-cut-review.md`). It is not
implemented.

Instead, every light reaching a surface point is evaluated with shadows:
`MAX_LIGHTS_PER_HIT = MAX_LIGHTS` (32) in `crates/omni-core/src/light.rs`.
No ranking cut means no pops and no lost light; shadow work per point is
bounded by `MAX_LIGHTS` (up to 32 bulb tests instead of 8). Lights out of
range or facing away still cost one distance test. Public names and
signatures are unchanged; only the value of `MAX_LIGHTS_PER_HIT` changes
(8 → 32). The integrator owns the ADR 0007 / design.md amendment.

Rejected alternative: top 8 shadowed plus the rest unshadowed. It keeps
the light sum, but a light still gains or loses its shadow when it crosses
rank 8, so the pop moves into shadows, and an unshadowed light leaks
through walls.

## Tests (`crates/omni-core/tests/light_many.rs`, `visual_marks.rs`)

- `equal_lights_at_one_place_add_up`: 1, 8, 9, 12, 32 equal shadowed lights
  at one place give exactly N × one light (rel. 1e-5). Fails on the old cut
  (9 lights gave 8×).
- `near_equal_lights_add_up`: 12 lights within 3 % match the analytic sum.
- `adding_a_light_never_lowers_irradiance`: 32 shadowed lights added one by
  one over a walled yard; no channel at any of >200 surface points drops
  (tolerance 1e-6).
- `a_moving_light_changes_only_its_own_share`: 16 lights, one sweeping
  through the ranking for 120 steps; irradiance equals the analytic sum
  every step.
- `many_moving_lights_render_deterministically_and_stay_continuous_under_pan`:
  16 lights, 4 moving, two runs identical; a one-cell pan shifts ≥ 99 % of
  cells unchanged.
- `visual_marks::more_than_eight_lights_and_each_reaches_its_own_corner`:
  updated, 10 lights at one point now all count.

## Case A comparison (walker moving, light ramp, pan)

`many_lights.py` renders through the Python binding with two builds of
`libomni_ffi`: Before = 45a4d71 logic (cut 8), After = this branch (all
lights = the reference). E1 walker moves ticks 60..180; E2 light 8 ramps
0.2 → 3.0 over 60 renders; E3 camera pans 1 cell per render, 40 renders.
`many_lights_cmp.py` counts pops (non-walker glyph changes the reference
lacks) and luma jumps (A > 16, reference < 4). Raw output: `cmp.txt`,
`celldiff.txt`.

| scene (lights) | run | before: pops max / frames>0 | before: luma jumps | after |
|---|---|---|---|---|
| lantern-lane (12) | E1 / E2 / E3 | 0 / 0, 0 / 0, 0 / 0 | 0 | 0 pops, 0 jumps |
| hill-corner (12) | E1 / E2 / E3 | 0 / 0, 0 / 0, 0 / 0 | 0 | 0 pops, 0 jumps |
| lantern-lane + 4 (16) | E1 | 15 / 52 of 120 | max 3 (2 frames) | 0, 0 |
| lantern-lane + 4 (16) | E2 | 9 / 55 of 60 | 0 | 0, 0 |
| lantern-lane + 4 (16) | E3 (pan) | 16 / 40 of 40 | 0 | 0, 0 |

After is the all-lights reference by construction, so its pop count is 0.

Do Case A frames change? hill-corner: no, byte-identical in all 221
frames. lantern-lane: yes, slightly: 1505 cells over 121 E1 frames change
colour by at most 2/255 per channel (fg and bg), 0 glyph changes; a few
points there get 9+ weak lights. Frames opened: `frames/lantern-lane/*.png`,
`frames/hill-corner/*.png` (render.py views, frame 121 / view frame), look
as before. v1 goldens: `git diff --stat 45a4d71 -- crates/omni-scene/tests/golden`
is empty.

## P2: Case B core gap (commit 978cdce)

Found: a mounted spot headlamp whose centre sits more than the bulb radius
(0.1) inside its car body lit nothing. Probe: lamp offset x 1.95 in a
4-long car lit the ground ahead (0.86); x 1.85 and 1.7 gave 0. The car's
own body blocked every shadow ray. Fix: a mounted light's shadow test
ignores its parent entity (`bulb_visibility(.., ignore)`); everything else
still shadows it. No shipped scene mounts a light, so Case A and
case-b-static frames are unchanged by this.

Tests (`crates/omni-core/tests/case_b_render.rs`):
- `headlamps_inside_the_nose_still_light_the_ground_ahead`: nose 1.95 and
  1.7 both light the ground ahead, nothing behind; a post ahead still
  shadows the pool (< 5 %).
- `the_headlamp_pool_is_drawn_ahead_and_follows_a_run_time_turn`: rendered
  frames (lamps on vs off) during a 90° turn by `set_pose_target`; the pool
  centroid stays within 0.05 rad of the heading at every 10th step and
  turns one way (yaw 0 → 1.571, pool −0.005 → 1.576, ~310 cells).

Not checked separately: orientation marks under run-time yaw (they read
the instance yaw that `set_heading` updates); case-b-drive.json was not
available on this branch.

## Commands

```
CARGO_TARGET_DIR=$PWD/target CARGO_BUILD_JOBS=4 cargo build --release -p omni-ffi
python3 docs/reports/engine-delivery/core7/many_lights.py <lib> <out> [16]
python3 docs/reports/engine-delivery/core7/many_lights_cmp.py <before> <after> [16]
python3 docs/reports/engine-delivery/core7/cell_diff.py <before> <after>
python3 assets/scenes/views/render.py assets/scenes/views/lantern-lane.views.json <out>
```

Before lib: built from this branch with `MAX_LIGHTS_PER_HIT` set back to
8 (the only logic difference to 45a4d71), then restored.
