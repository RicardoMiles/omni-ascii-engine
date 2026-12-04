#!/usr/bin/env python3
"""Generates assets/models/vehicles.json: the original Case B vehicles.

Run from the repository root:  python3 assets/models/gen/vehicles.py
Same omni-assets v1 format and part helpers as models.py; Python standard
library only. All designs are original.

Conventions: asset origin = bottom centre of the collision box, Z up,
1 unit = 1 tile. A vehicle faces +X (its front, headlamps and grille are
at +X); left is +Y. Scenes turn it with `visual.yaw_deg`.

Two vehicles from one builder:
- `rover`: the leader. Long, low estate with a flat roof and roof rack,
  square headlamps, a pale side stripe, amber paint.
- `pod`: the companion. Short and tall, rounded roof, round headlamps,
  two-tone cream over mint, spare wheel on the tail gate, no rack.

Glyph groups per surface kind (the brightest glyph names the surface):
body sides `=` (horizontal courses), hood `/` (diagonal), roof `#`
(dense), glass `|` (vertical strands), tyres `O`, chrome `_`/`=`,
grille `-` rows, headlamps `O` (emissive), tail lamps `=` red.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from models import NOISE, STRANDS, bricks, box, cyl, ell, library, rows, surface, write  # noqa: E402

SURFACES = [
    # Paint. Sides use horizontal courses, hoods a diagonal mark, roofs a
    # dense mark, so each panel reads by its marks as well as its light.
    surface("rover-paint", ".:-=", "#2a1206", "#f08c30", rows(0.16),
            feature=0.2, variation=0.3, seed=71, emissive=0.3),
    surface("rover-hood", " .,/", "#2a1206", "#f0a048", NOISE,
            feature=0.25, variation=0.25, seed=72, emissive=0.3),
    surface("rover-roof", ".:+#", "#1a0c08", "#9a5c30", NOISE,
            feature=0.25, variation=0.3, seed=73),
    surface("rover-stripe", ".-=", "#2a2414", "#f0e4b8", NOISE,
            feature=0.2, variation=0.1, seed=74),
    surface("pod-paint", ".:-=", "#3a2c14", "#ffdc98", rows(0.16),
            feature=0.2, variation=0.3, seed=75, emissive=0.4),
    surface("pod-lower", ".:-=", "#06140e", "#5cbc96", rows(0.12),
            feature=0.2, variation=0.3, seed=76, emissive=0.12),
    surface("pod-hood", " .,/", "#3a2c14", "#ffe0a0", NOISE,
            feature=0.25, variation=0.25, seed=77, emissive=0.4),
    surface("pod-roof", ".:+#", "#2a2010", "#e0c488", NOISE,
            feature=0.25, variation=0.3, seed=78, emissive=0.3),
    # Glass: dark blue-green with vertical streaks (strands on upright
    # faces) and a faint own light, so windows read as a band of `|` even
    # away from lamps.
    surface("car-glass", " .:|", "#0a1418", "#a8dcf0", STRANDS,
            feature=0.1, variation=0.5, seed=79, emissive=0.3, bg="#0a161c"),
    # Tyres: a mid grey rubber with a small own light, so wheels read as
    # round marks on dark ground and gravel from every heading.
    surface("tyre", ".:oO", "#18181a", "#a0a09c", NOISE,
            feature=0.1, variation=0.2, seed=80, emissive=0.2),
    # Wheel-arch flare: lighter than the dark trim, a ring round each tyre.
    surface("wheel-arch", ".:;=", "#121214", "#8a8e98", NOISE,
            feature=0.12, variation=0.2, seed=91, emissive=0.1),
    surface("hub", ".:*", "#2a2a28", "#e8e8e0", NOISE,
            feature=0.1, variation=0.1, seed=81, emissive=0.2),
    # Dark trim: wheel-arch flares, lamp housings, door seams, underbody.
    surface("car-trim", " .:;", "#030303", "#30343a", NOISE,
            feature=0.15, variation=0.2, seed=82),
    surface("chrome", "._-=", "#202226", "#e0e4ec", rows(0.05),
            feature=0.1, variation=0.2, seed=83),
    surface("grille", " .-", "#020202", "#7a7c80", rows(0.045),
            feature=0.1, variation=0.3, seed=84),
    surface("headlamp", "+*oO", "#a08020", "#fff0a0", NOISE,
            feature=0.1, variation=0.15, seed=85, emissive=1.0, bg="#5a4a10"),
    surface("taillamp", ".:=", "#400806", "#ff4030", NOISE,
            feature=0.1, variation=0.1, seed=86, emissive=0.8, bg="#300404"),
    surface("plate", ".:=", "#1a1a14", "#d8d4b4", NOISE,
            feature=0.1, variation=0.1, seed=87),
    surface("rack", ".:!|", "#0a0a0c", "#8a8e98", NOISE,
            feature=0.1, variation=0.2, seed=88),
    # Case B ground: pale warm gravel that shows warm light clearly (light
    # glyphs and a high lit colour), dark under the cold ambient.
    surface("gravel", "  ..,:;=+#", "#030405", "#94805a", bricks(0.35, 0.25),
            feature=0.15, variation=0.5, seed=90, anchor="world", bg_share=0.1),
    # Case B ambience: small yellow-green glowing points (decor).
    surface("firefly", "'*", "#606a10", "#e8ff70", NOISE,
            feature=0.1, variation=0.2, seed=89, emissive=1.0, bg="#141a04"),
]


def vehicle(id, length, width, body_h, cabin_h, paint, hood, roof, lower=None,
            stripe=None, cabin_front=0.62, cabin_back=0.86, lamps="square",
            rack=False, round_roof=False, spare=False, wheel_r=0.42):
    """One vehicle facing +X. `length`/`width` are the body's full size;
    `body_h` the height of the body top (hood line) and `cabin_h` the
    cabin height above it. `cabin_front`/`cabin_back` are the cabin's
    front and back as a share of the half length (front > 0, back < 0)."""
    a, b = length / 2, width / 2
    floor = wheel_r * 0.95             # body underside
    zb = (floor + body_h) / 2          # body centre height
    hb = (body_h - floor) / 2          # body half height
    lower = lower or paint
    x_f, x_b = a * cabin_front, -a * cabin_back
    cx, chx = (x_f + x_b) / 2, (x_f - x_b) / 2
    cz = body_h + cabin_h / 2
    wx = a - wheel_r - 0.35            # axle positions ±wx
    wy = b - 0.02  # tyres stand flush with the body side, so they show from the front
    parts = [
        # Body: a box with rounded nose and tail (ellipsoid ends), a dark
        # underbody between the wheels.
        box("body", lower, (a - 0.25, b - 0.02, hb), (0, 0, zb)),
        ell("nose", lower, (0.3, b - 0.03, hb + 0.02), (a - 0.28, 0, zb)),
        ell("tail", lower, (0.24, b - 0.03, hb + 0.02), (-a + 0.25, 0, zb)),
        box("underbody", "car-trim", (a - 0.4, b - 0.12, 0.08), (0, 0, floor - 0.02)),
        # Hood: a thin panel on the body top in front of the cabin, sloping
        # down to the nose.
        box("hood", hood, (0.5 * (a - x_f) + 0.05, b - 0.06, 0.05),
            ((a + x_f) / 2 - 0.05, 0, body_h + 0.02), (0, 7, 0)),
        # Belt line where body meets glass, and the bumper bars.
        box("belt", "chrome", (a - 0.3, b + 0.005, 0.025), (0, 0, body_h)),
        box("bumper_f", "chrome", (0.08, b + 0.02, 0.09), (a + 0.04, 0, floor + 0.12)),
        box("bumper_b", "chrome", (0.08, b + 0.02, 0.09), (-a - 0.02, 0, floor + 0.12)),
        box("plate_f", "plate", (0.015, 0.22, 0.06), (a + 0.13, 0, floor + 0.13)),
        # Grille between the headlamps: horizontal slots.
        box("grille", "grille", (0.03, b * 0.4, 0.13), (a + 0.0, 0, zb + 0.05)),
        # Wheels: tyre, hub, and a dark arch flare ring standing just
        # inside the tyre's outer face.
    ]
    for i, (sx, sy) in enumerate([(1, 1), (1, -1), (-1, 1), (-1, -1)]):
        x, y = sx * wx, sy * wy
        parts.append(cyl(f"tyre{i}", "tyre", wheel_r, 0.14, (x, y, wheel_r), (90, 0, 0)))
        parts.append(cyl(f"hub{i}", "hub", wheel_r * 0.45, 0.02,
                         (x, sy * (wy + 0.15), wheel_r), (90, 0, 0)))
        parts.append(cyl(f"arch{i}", "wheel-arch", wheel_r + 0.11, 0.04,
                         (x, sy * (wy + 0.08), wheel_r + 0.06), (90, 0, 0)))
    # Cabin: glass block with paint pillars standing just proud of it, a
    # raked windscreen, and a flat (rover) or rounded (pod) roof.
    parts += [
        box("cabin", "car-glass", (chx, b - 0.14, cabin_h / 2), (cx, 0, cz)),
        box("windscreen", "car-glass", (0.04, b - 0.16, cabin_h / 2 + 0.04),
            (x_f + 0.1, 0, cz - 0.02), (0, -28, 0)),
        box("pillar_b", paint, (0.06, b - 0.13, cabin_h / 2), (cx + 0.1 * chx, 0, cz)),
        box("pillar_c", paint, (0.13, b - 0.13, cabin_h / 2), (x_b + 0.1, 0, cz)),
    ]
    for sy in (1, -1):
        parts.append(box(f"pillar_a{'l' if sy > 0 else 'r'}", paint, (0.04, 0.05, cabin_h / 2 + 0.04),
                         (x_f + 0.1, sy * (b - 0.17), cz - 0.02), (0, -28, 0)))
    top = body_h + cabin_h
    if round_roof:
        # Shallow dome: its lower half sits inside the cabin. (A carve
        # would also cut the cabin and pillars: carves act on every part.)
        parts.append(ell("roof", roof, (chx - 0.05, b - 0.3, 0.14), (cx, 0, top - 0.01)))
    else:
        parts.append(box("roof", roof, (chx - 0.08, b - 0.3, 0.05), (cx, 0, top + 0.04)))
        # Roof rim: a thin dark lip round the panel, between glass and roof.
        parts.append(box("roof_rim", "car-trim", (chx - 0.02, b - 0.25, 0.02), (cx, 0, top + 0.005)))
    # Door seams and handles on both sides, mirrors on the A pillars.
    for sy, side in ((1, "l"), (-1, "r")):
        y = sy * (b - 0.005)
        parts.append(box(f"seam_{side}", "car-trim", (0.015, 0.012, hb), (cx + 0.1 * chx - 0.06, y, zb)))
        parts.append(box(f"handle_{side}", "chrome", (0.08, 0.015, 0.02),
                         (cx + 0.1 * chx + 0.3, y, body_h - 0.12)))
        parts.append(box(f"mirror_{side}", paint, (0.08, 0.1, 0.06),
                         (x_f + 0.05, sy * (b + 0.08), body_h + 0.12)))
        # Tail lamps.
        parts.append(box(f"tail_{side}", "taillamp", (0.03, 0.12, 0.09),
                         (-a - 0.0, sy * (b - 0.2), body_h - 0.16)))
        # Headlamp housing and lens.
        ly = sy * (b - 0.27)
        if lamps == "round":
            parts.append(cyl(f"lamp_rim_{side}", "car-trim", 0.16, 0.04,
                             (a + 0.0, ly, zb + 0.07), (0, 90, 0)))
            parts.append(cyl(f"lamp_{side}", "headlamp", 0.12, 0.03,
                             (a + 0.04, ly, zb + 0.07), (0, 90, 0)))
        else:
            parts.append(box(f"lamp_rim_{side}", "car-trim", (0.04, 0.2, 0.11),
                             (a + 0.0, ly, zb + 0.07)))
            parts.append(box(f"lamp_{side}", "headlamp", (0.03, 0.16, 0.08),
                             (a + 0.04, ly, zb + 0.07)))
    # Dark rocker band along the lower sides, under the doors.
    parts.append(box("rocker", "car-trim", (a - 0.45, b + 0.006, 0.07), (0, 0, floor + 0.08)))
    if stripe:
        parts.append(box("stripe", stripe, (a - 0.35, b + 0.004, 0.035), (0, 0, zb + 0.06)))
    if lower != paint:
        # Two-tone: the upper body band in the main paint.
        parts.append(box("upper", paint, (a - 0.3, b + 0.003, (body_h - zb) / 2 - 0.02),
                         (0, 0, (body_h + zb) / 2 + 0.01)))
    if rack:
        for sy in (1, -1):
            parts.append(box(f"rail_{'l' if sy > 0 else 'r'}", "rack", (chx - 0.12, 0.025, 0.025),
                             (cx, sy * (b - 0.34), top + 0.16)))
        for i, f in enumerate((-0.75, 0.75)):
            parts.append(box(f"bar{i}", "rack", (0.025, b - 0.32, 0.02),
                             (cx + f * chx, 0, top + 0.19)))
    if spare:
        parts.append(cyl("spare", "tyre", 0.34, 0.08, (-a - 0.08, 0, zb + 0.2), (0, 90, 0)))
        parts.append(cyl("spare_hub", "hub", 0.15, 0.02, (-a - 0.17, 0, zb + 0.2), (0, 90, 0)))
    return {"id": id, "parts": parts}


# Collision sizes (length, width, height) shared with assets/scenes/gen/case_b.py.
ROVER = (4.4, 2.0, 2.05)
POD = (3.3, 1.8, 2.15)


def rover():
    return vehicle("rover", ROVER[0], ROVER[1], body_h=1.1, cabin_h=0.66,
                   paint="rover-paint", hood="rover-hood", roof="rover-roof",
                   stripe="rover-stripe", cabin_front=0.15, cabin_back=0.66,
                   lamps="square", rack=True)


def pod():
    return vehicle("pod", POD[0], POD[1], body_h=1.05, cabin_h=0.8,
                   paint="pod-paint", hood="pod-hood", roof="pod-roof", lower="pod-lower",
                   cabin_front=0.36, cabin_back=0.86, lamps="round", round_roof=True,
                   spare=True, wheel_r=0.38)


def firefly():
    """A glowing point for Case B ambience (decor, no light)."""
    return {"id": "firefly", "parts": [ell("glow", "firefly", (0.06, 0.06, 0.06), (0, 0, 0.06))]}


if __name__ == "__main__":
    write("vehicles.json", library(surfaces=SURFACES, assets=[rover(), pod(), firefly()]))
