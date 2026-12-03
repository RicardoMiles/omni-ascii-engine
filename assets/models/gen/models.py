#!/usr/bin/env python3
"""Generates the original omni-assets v1 libraries in assets/models/.

Run from the repository root:  python3 assets/models/gen/models.py
The JSON files it writes are the committed source of truth for the engine;
this script only saves typing for repeated parts (balusters, blades,
windows). Python standard library only. All designs are original.

Conventions (design.md §2, ADR 0005): asset origin = bottom centre of the
entity's collision box; Z up; 1 unit = 1 tile. Buildings face -Y (their
front looks toward the default camera at yaw 45°). The character faces +X
(the simulation turns it to face its move direction).
"""

import json
import math
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")


def box(name, surface, half, offset, rot=(0, 0, 0), role="solid"):
    return part(name, surface, {"type": "box", "half": list(half)}, offset, rot, role)


def wedge(name, surface, half, offset, rot=(0, 0, 0)):
    return part(name, surface, {"type": "wedge", "half": list(half)}, offset, rot)


def ell(name, surface, radii, offset, rot=(0, 0, 0), role="solid"):
    return part(name, surface, {"type": "ellipsoid", "radii": list(radii)}, offset, rot, role)


def cyl(name, surface, r, hh, offset, rot=(0, 0, 0), role="solid"):
    return part(
        name, surface, {"type": "cylinder", "radius": r, "half_height": hh}, offset, rot, role
    )


def cone(name, surface, r, hh, offset, rot=(0, 0, 0)):
    return part(name, surface, {"type": "cone", "radius": r, "half_height": hh}, offset, rot)


def part(name, surface, shape, offset, rot, role="solid"):
    p = {}
    if name:
        p["name"] = name
    p["shape"] = shape
    p["surface"] = surface
    p["offset"] = [round(v, 4) for v in offset]
    if any(rot):
        p["rotation_deg"] = [round(v, 3) for v in rot]
    if role != "solid":
        p["role"] = role
    return p


def surface(id, ramp, dark, lit, pattern=None, feature=None, variation=None,
            seed=None, anchor=None, emissive=None, bg=None):
    s = {"id": id, "ramp": ramp, "dark": dark, "lit": lit}
    for k, v in [("bg", bg), ("pattern", pattern), ("feature", feature),
                 ("variation", variation), ("seed", seed), ("anchor", anchor),
                 ("emissive", emissive)]:
        if v is not None:
            s[k] = v
    return s


def rows(period):
    return {"type": "rows", "period": period}


def bricks(w, h):
    return {"type": "bricks", "width": w, "height": h}


NOISE = {"type": "noise"}
STRANDS = {"type": "strands"}


def write(name, lib):
    path = os.path.join(OUT, name)
    with open(path, "w") as f:
        json.dump(lib, f, indent=1)
        f.write("\n")
    print("wrote", os.path.relpath(path))


def library(surfaces=(), assets=()):
    return {"schema": "omni-assets", "version": 1,
            "surfaces": list(surfaces), "assets": list(assets)}


# ---------------------------------------------------------------- surfaces
# `lit` is the colour under white light of intensity 1; scenes light them
# with a cold dim ambient and warm point lights. Ramps run sparse → dense.
SURFACES = [
    # Buildings
    surface("stone-plinth", ".,:;=+*#", "#101218", "#8a8580", bricks(0.55, 0.28),
            feature=0.3, variation=0.6, seed=11, anchor="world"),
    surface("timber-wall", ".:-=+*#%", "#14110f", "#a89a86", rows(0.32),
            feature=0.35, variation=0.55, seed=12),
    surface("roof-slate", ".,-~=^*#", "#0e0f14", "#76625a", rows(0.3),
            feature=0.28, variation=0.65, seed=13),
    surface("trim-wood", ".:;!|I#", "#120c08", "#86603e", rows(0.15),
            feature=0.25, variation=0.4, seed=14),
    surface("door-wood", ".:;|!I#H", "#100a06", "#7a5232", NOISE,
            feature=0.22, variation=0.5, seed=15),
    surface("window-glow", "-=+*o#@", "#6a3a14", "#ffc778", NOISE,
            feature=0.3, variation=0.35, seed=16, emissive=1.0, bg="#2a1606"),
    surface("chimney-brick", ".:=+#", "#120c0c", "#8a4e40", bricks(0.3, 0.15),
            feature=0.2, variation=0.5, seed=17),
    # Ground and nature
    surface("grass-ground", " .,'`\";:", "#06100a", "#4f7d3c", STRANDS,
            feature=0.35, variation=0.85, seed=21, anchor="world"),
    surface("path-stone", ".,:oO0@", "#0e0e10", "#968c7c", bricks(0.6, 0.4),
            feature=0.3, variation=0.6, seed=22, anchor="world"),
    surface("dirt", ".,:;", "#0c0a08", "#6a5640", NOISE,
            feature=0.4, variation=0.7, seed=23, anchor="world"),
    surface("bark", ".:|!lI", "#0c0806", "#6a4a30", rows(0.18),
            feature=0.2, variation=0.5, seed=24),
    surface("foliage", ".,;:*%&@", "#040c06", "#3f7438", STRANDS,
            feature=0.3, variation=0.9, seed=25),
    surface("foliage-dark", ".,;:%&#", "#030805", "#2c5a34", STRANDS,
            feature=0.3, variation=0.9, seed=26),
    surface("grass-blade", "',;/|\\", "#061008", "#6a9a48", STRANDS,
            feature=0.15, variation=0.8, seed=27),
    surface("flower", ".*o@", "#200810", "#d87890", NOISE,
            feature=0.2, variation=0.5, seed=28),
    # Props
    surface("iron", ".:!|I", "#08090c", "#5a606c", NOISE,
            feature=0.2, variation=0.3, seed=31),
    surface("lamp-glass", "o*O@", "#80501c", "#ffe0a0", NOISE,
            feature=0.15, variation=0.25, seed=32, emissive=1.0, bg="#3a2008"),
    surface("deck-wood", ".:=#", "#100a06", "#8e6a44", rows(0.2),
            feature=0.25, variation=0.5, seed=33, anchor="world"),
    surface("rail-wood", ".:!|", "#100a06", "#7a5a3a", NOISE,
            feature=0.2, variation=0.3, seed=34),
    # Character
    surface("coat", ".:;=+x%", "#1c0c0a", "#9a4232", rows(0.11),
            feature=0.18, variation=0.6, seed=41),
    surface("trousers", ".:;+", "#0a0c14", "#4a5470", rows(0.09),
            feature=0.15, variation=0.4, seed=42),
    surface("boots", ".:oO", "#0c0806", "#5a3e2a", NOISE,
            feature=0.12, variation=0.3, seed=43),
    surface("skin", ".:oO", "#2a160c", "#e0aa84", NOISE,
            feature=0.12, variation=0.2, seed=44),
    surface("hat-felt", ".-=#", "#0c0a08", "#5e4a36", rows(0.07),
            feature=0.12, variation=0.5, seed=45),
    surface("hat-band", ".=#", "#201408", "#c8963c", NOISE,
            feature=0.1, variation=0.2, seed=46),
    surface("scarf", ".~=%", "#201a06", "#d0b050", rows(0.06),
            feature=0.1, variation=0.5, seed=47),
    surface("canvas", ".:=#", "#100e08", "#8a7e58", rows(0.08),
            feature=0.12, variation=0.5, seed=48),
    surface("staff-wood", ".:|!", "#0e0804", "#94704a", NOISE,
            feature=0.12, variation=0.3, seed=49),
]


# ---------------------------------------------------------------- house
def arched_opening(prefix, x, y_face, sill_z, w, h, depth, glass_surface, facing="-y"):
    """Arched opening carved into a wall face with an inset pane.

    `facing` is the outward normal of the wall: "-y" (front) or "-x"
    (side). The opening is `w` wide with a rectangular part `h` tall from
    `sill_z`, topped by a half-circle of radius `w/2`.
    """
    r = w / 2
    zc = sill_z + h / 2
    top = sill_z + h
    parts = []
    if facing == "-y":
        place = lambda u, n, z: (x + u, y_face + n, z)  # u along X, n along -face normal
        rot_disc = (90, 0, 0)
        half_box = lambda hu, hn, hz: (hu, hn, hz)
    else:
        place = lambda u, n, z: (y_face + n, x + u, z)
        rot_disc = (0, 90, 0)
        half_box = lambda hu, hn, hz: (hn, hu, hz)
    # Carve parts remove volume from every solid part of the asset, so the
    # recess runs from just outside the wall face (n = -0.02) to the front
    # of the pane only; the pane and the grille stay outside the carve.
    # A solid behind a carve stays hidden by the wall, so the pane is the
    # back of a second, thin carve whose exposed cavity wall takes the
    # glass material (design.md §2: cavity walls use the carve material).
    lo, hi = -0.02, depth - 0.04
    parts.append(box(f"{prefix}_cut", "trim-wood",
                     half_box(r, (hi - lo) / 2, h / 2), place(0, (hi + lo) / 2, zc),
                     role="carve"))
    parts.append(cyl(f"{prefix}_arch_cut", "trim-wood", r, (hi - lo) / 2,
                     place(0, (hi + lo) / 2, top), rot_disc, role="carve"))
    g0, g1 = hi - 0.02, depth
    parts.append(box(f"{prefix}_pane", glass_surface,
                     half_box(r - 0.02, (g1 - g0) / 2, h / 2), place(0, (g1 + g0) / 2, zc),
                     role="carve"))
    parts.append(cyl(f"{prefix}_pane_top", glass_surface, r - 0.02, (g1 - g0) / 2,
                     place(0, (g1 + g0) / 2, top), rot_disc, role="carve"))
    # Grille: mullion and transom just in front of the wall face.
    parts.append(box(f"{prefix}_mullion", "trim-wood", half_box(0.035, 0.025, (h + r) / 2),
                     place(0, -0.05, sill_z + (h + r) / 2)))
    parts.append(box(f"{prefix}_transom", "trim-wood", half_box(r, 0.025, 0.03),
                     place(0, -0.05, top)))
    # Sill sticking out of the wall.
    parts.append(box(f"{prefix}_sill", "trim-wood", half_box(r + 0.1, 0.1, 0.05),
                     place(0, -0.06, sill_z - 0.05)))
    return parts


def roof_slabs(hx, hy, wall_h, gable, eave=0.5, end=0.45, t=0.14):
    """Two thin slabs lying on the gable slopes (ridge along X at y = 0)."""
    theta = math.atan2(gable, hy)
    slope = math.hypot(hy, gable)
    length = slope + eave + t
    parts = []
    for name, sign in (("roof_front", -1), ("roof_back", 1)):
        # Unit vector from the eave up to the ridge, in (y, z).
        dy, dz = -sign * math.cos(theta), math.sin(theta)
        # Outward normal (away from the house, up).
        ny, nz = sign * math.sin(theta), math.cos(theta)
        # Eave end of the slab's underside, pushed out by the overhang.
        ey, ez = sign * hy - eave * dy, wall_h - eave * dz
        cy = ey + dy * length / 2 + ny * t / 2
        cz = ez + dz * length / 2 + nz * t / 2
        rot_x = math.degrees(theta) * (1 if sign < 0 else -1)
        parts.append(box(name, "roof-slate", (hx + end, length / 2, t / 2), (0, cy, cz),
                         (rot_x, 0, 0)))
    return parts


def house():
    hx, hy, wall_h = 3.0, 2.4, 3.4
    gable = 2.9  # ridge height above the walls: ~50 degree pitch
    parts = [
        box("plinth", "stone-plinth", (hx + 0.12, hy + 0.12, 0.25), (0, 0, 0.25)),
        box("walls", "timber-wall", (hx, hy, wall_h / 2), (0, 0, wall_h / 2)),
        # Corner posts and a beam under the eaves (half-timbering).
        box("post_fl", "trim-wood", (0.1, 0.1, wall_h / 2), (-hx, -hy, wall_h / 2)),
        box("post_fr", "trim-wood", (0.1, 0.1, wall_h / 2), (hx, -hy, wall_h / 2)),
        box("post_bl", "trim-wood", (0.1, 0.1, wall_h / 2), (-hx, hy, wall_h / 2)),
        box("beam_front", "trim-wood", (hx, 0.08, 0.1), (0, -hy - 0.02, wall_h - 0.1)),
        box("beam_side", "trim-wood", (0.08, hy, 0.1), (-hx - 0.02, 0, wall_h - 0.1)),
        # Steep gable roof: two slate slabs on the gable slopes, overhanging
        # the eaves and both gable ends.
        *roof_slabs(hx, hy, wall_h, gable),
        box("ridge", "trim-wood", (hx + 0.5, 0.1, 0.07), (0, 0, wall_h + gable + 0.12)),
        # Chimney through the back slope.
        box("chimney", "chimney-brick", (0.3, 0.3, 1.2), (1.6, 1.0, wall_h + gable - 0.3)),
        box("chimney_cap", "iron", (0.38, 0.38, 0.06), (1.6, 1.0, wall_h + gable + 0.96)),
    ]
    # Front (-Y): two arched windows either side of an arched door.
    for i, x in enumerate((-1.75, 1.75)):
        parts += arched_opening(f"win{i}", x, -hy, 0.95, 1.0, 1.15, 0.14, "window-glow")
    door = arched_opening("door", 0.0, -hy, 0.5, 1.1, 1.3, 0.14, "door-wood")
    # The door has no sill; keep cuts, leaf and frame.
    parts += [p for p in door if not p["name"].endswith(("_sill", "_mullion", "_transom"))]
    parts.append(box("step", "stone-plinth", (0.75, 0.3, 0.12), (0, -hy - 0.3, 0.38)))
    # Door lantern glow (small warm transom over the door).
    # Side (-X): one tall arched window.
    parts += arched_opening("side", 0.0, -hx, 0.95, 1.0, 1.2, 0.14, "window-glow", facing="-x")
    # Round gable window in the -X gable end, under the overhang.
    parts.append(cyl("gable_cut", "trim-wood", 0.34, 0.1, (-hx + 0.08, 0, wall_h + 0.8),
                     (0, 90, 0), role="carve"))
    parts.append(cyl("gable_pane", "window-glow", 0.31, 0.05, (-hx + 0.2, 0, wall_h + 0.8),
                     (0, 90, 0), role="carve"))
    # The gable triangle wall itself (fills the roof's end under the
    # overhang so the gable reads as wall, not roof).
    parts.append(wedge("gable_wall", "timber-wall", (hx, hy, gable / 2),
                       (0, 0, wall_h + gable / 2)))
    return {"id": "steep-house", "parts": parts}


# ---------------------------------------------------------------- terrace
def terrace():
    """Raised wooden terrace 3.2 × 2.2 at height 0.9 with railings on the
    front (-Y) and side (-X) edges, steps on the +X side."""
    hx, hy, deck_z = 1.6, 1.1, 0.9
    parts = [
        box("deck", "deck-wood", (hx, hy, 0.08), (0, 0, deck_z)),
        box("skirt", "trim-wood", (hx, 0.04, 0.2), (0, -hy, deck_z - 0.25)),
        box("skirt_side", "trim-wood", (0.04, hy, 0.2), (-hx, 0, deck_z - 0.25)),
    ]
    for i, (x, y) in enumerate([(-hx, -hy), (hx, -hy), (-hx, hy), (hx, hy)]):
        parts.append(cyl(f"leg{i}", "rail-wood", 0.08, deck_z / 2, (x, y, deck_z / 2)))
    rail_h = 0.75
    top = deck_z + rail_h
    parts.append(box("rail_front", "rail-wood", (hx, 0.05, 0.05), (0, -hy, top)))
    parts.append(box("rail_side", "rail-wood", (0.05, hy, 0.05), (-hx, 0, top)))
    for i, (x, y) in enumerate([(-hx, -hy), (hx, -hy), (-hx, hy)]):
        parts.append(cyl(f"newel{i}", "rail-wood", 0.06, rail_h / 2 + 0.05,
                         (x, y, deck_z + rail_h / 2 + 0.05)))
    n = 8
    for i in range(1, n):
        x = -hx + 2 * hx * i / n
        parts.append(cyl(f"bal_f{i}", "rail-wood", 0.025, rail_h / 2, (x, -hy, deck_z + rail_h / 2)))
    m = 5
    for i in range(1, m):
        y = -hy + 2 * hy * i / m
        parts.append(cyl(f"bal_s{i}", "rail-wood", 0.025, rail_h / 2, (-hx, y, deck_z + rail_h / 2)))
    # Two steps down on the +X side.
    parts.append(box("step_hi", "deck-wood", (0.2, 0.5, 0.06), (hx + 0.2, 0, 0.6)))
    parts.append(box("step_lo", "deck-wood", (0.2, 0.5, 0.06), (hx + 0.6, 0, 0.3)))
    return {"id": "terrace", "parts": parts}


# ---------------------------------------------------------------- nature
def broadleaf_tree():
    parts = [
        cyl("trunk", "bark", 0.17, 1.1, (0, 0, 1.1)),
        cyl("branch", "bark", 0.07, 0.45, (0.28, 0, 1.9), (0, 35, 0)),
        ell("crown", "foliage", (1.15, 1.05, 0.85), (0, 0, 2.75)),
        ell("crown_l", "foliage-dark", (0.75, 0.7, 0.6), (-0.65, 0.35, 2.35)),
        ell("crown_r", "foliage", (0.7, 0.75, 0.6), (0.6, -0.45, 2.45)),
        ell("crown_top", "foliage", (0.6, 0.6, 0.5), (0.15, 0.1, 3.45)),
        # Notches: a ragged crown edge, not a smooth blob.
        ell("notch0", "foliage-dark", (0.35, 0.35, 0.3), (-0.95, -0.55, 2.95), role="carve"),
        ell("notch1", "foliage-dark", (0.3, 0.3, 0.3), (0.95, 0.45, 3.0), role="carve"),
        ell("notch2", "foliage-dark", (0.28, 0.28, 0.25), (0.2, -1.0, 2.6), role="carve"),
    ]
    return {"id": "broadleaf-tree", "parts": parts}


def conifer():
    parts = [cyl("trunk", "bark", 0.12, 0.45, (0, 0, 0.45))]
    for i, (r, hh, z) in enumerate([(0.95, 0.75, 1.3), (0.75, 0.65, 2.0), (0.5, 0.55, 2.65)]):
        parts.append(cone(f"tier{i}", "foliage-dark" if i % 2 else "foliage", r, hh, (0, 0, z)))
    return {"id": "conifer", "parts": parts}


def grass_clump():
    parts = []
    # Golden-angle spiral of tilted blades; deterministic.
    for i in range(9):
        a = i * 2.39996
        d = 0.05 + 0.035 * i
        x, y = d * math.cos(a), d * math.sin(a)
        h = 0.22 + 0.05 * ((i * 7) % 3)
        tilt_x = 18 * math.sin(a)
        tilt_y = -18 * math.cos(a)
        parts.append(cone(f"blade{i}", "grass-blade", 0.06, h / 2, (x, y, h / 2),
                          (tilt_x, tilt_y, 0)))
    return {"id": "grass-clump", "parts": parts}


def bush():
    return {"id": "bush", "parts": [
        ell("b0", "foliage", (0.55, 0.5, 0.38), (0, 0, 0.35)),
        ell("b1", "foliage-dark", (0.38, 0.35, 0.3), (0.35, 0.25, 0.3)),
        ell("b2", "foliage", (0.32, 0.32, 0.28), (-0.3, -0.25, 0.42)),
        ell("f0", "flower", (0.07, 0.07, 0.06), (0.1, -0.42, 0.55)),
        ell("f1", "flower", (0.07, 0.07, 0.06), (-0.35, -0.1, 0.66)),
        ell("f2", "flower", (0.07, 0.07, 0.06), (0.4, -0.05, 0.55)),
    ]}


# ---------------------------------------------------------------- props
def lamp_post():
    """Iron lamp post, lantern at z ≈ 2.55 (put the scene's PointLight there)."""
    return {"id": "lamp-post", "parts": [
        cyl("base", "iron", 0.18, 0.12, (0, 0, 0.12)),
        cyl("pole", "iron", 0.05, 1.2, (0, 0, 1.4)),
        cyl("collar", "iron", 0.09, 0.05, (0, 0, 2.2)),
        box("cage", "iron", (0.17, 0.17, 0.02), (0, 0, 2.27)),
        box("glass", "lamp-glass", (0.13, 0.13, 0.24), (0, 0, 2.52)),
        cyl("bar0", "iron", 0.02, 0.25, (-0.15, -0.15, 2.52)),
        cyl("bar1", "iron", 0.02, 0.25, (0.15, -0.15, 2.52)),
        cyl("bar2", "iron", 0.02, 0.25, (-0.15, 0.15, 2.52)),
        cone("cap", "iron", 0.24, 0.13, (0, 0, 2.9)),
        ell("finial", "iron", (0.04, 0.04, 0.06), (0, 0, 3.06)),
    ]}


def crate_stack():
    """Two stacked plank crates and a leaning board (a light blocker)."""
    return {"id": "crate-stack", "parts": [
        box("crate0", "deck-wood", (0.45, 0.45, 0.45), (0, 0, 0.45)),
        box("crate1", "door-wood", (0.38, 0.38, 0.38), (0.05, -0.02, 1.28), (0, 0, 12)),
        box("band0", "iron", (0.47, 0.47, 0.03), (0, 0, 0.75)),
        box("board", "rail-wood", (0.05, 0.42, 1.1), (-0.52, 0, 1.05), (0, -8, 0)),
    ]}


def fence():
    """2-unit fence segment along X: two posts and two rails."""
    return {"id": "fence", "parts": [
        box("post0", "rail-wood", (0.06, 0.06, 0.45), (-1.0, 0, 0.45)),
        box("post1", "rail-wood", (0.06, 0.06, 0.45), (1.0, 0, 0.45)),
        box("rail_hi", "rail-wood", (1.0, 0.03, 0.04), (0, 0, 0.72)),
        box("rail_lo", "rail-wood", (1.0, 0.03, 0.04), (0, 0, 0.35)),
    ]}


# ---------------------------------------------------------------- character
def wanderer():
    """Original traveller: wide-brim hat, long coat with fold rows, scarf,
    bedroll pack, boots, swinging arms; carries a tall staff in the right
    hand. Faces +X; left is +Y. ~2.45 units tall."""
    hip = 0.95
    sh = 1.72
    parts = [
        # Legs and boots (each leg joint moves its leg and boot).
        cyl("leg_l", "trousers", 0.09, 0.4, (0, 0.13, hip - 0.4)),
        box("boot_l", "boots", (0.17, 0.09, 0.08), (0.05, 0.13, 0.08)),
        cyl("leg_r", "trousers", 0.09, 0.4, (0, -0.13, hip - 0.4)),
        box("boot_r", "boots", (0.17, 0.09, 0.08), (0.05, -0.13, 0.08)),
        # Long coat: flared skirt (cone), torso, belt.
        cone("coat_skirt", "coat", 0.38, 0.46, (0, 0, 1.16)),
        ell("torso", "coat", (0.22, 0.27, 0.36), (0, 0, 1.42)),
        cyl("belt", "hat-band", 0.235, 0.035, (0, 0, 1.17)),
        # Bedroll pack on the back (-X), lying along Y.
        cyl("pack", "canvas", 0.12, 0.22, (-0.27, 0, 1.55), (90, 0, 0)),
        # Scarf and head.
        cyl("scarf", "scarf", 0.17, 0.06, (0.0, 0, 1.79)),
        box("scarf_tail", "scarf", (0.03, 0.07, 0.16), (0.16, 0.08, 1.62), (0, -10, 0)),
        ell("head", "skin", (0.16, 0.15, 0.18), (0.05, 0, 1.97)),
        ell("nose", "skin", (0.045, 0.035, 0.04), (0.21, 0, 1.95)),
        # Wide-brim hat with a band and a dented crown.
        cyl("hat_brim", "hat-felt", 0.42, 0.025, (0, 0, 2.12), (0, -8, 0)),
        cyl("hat_band", "hat-band", 0.2, 0.035, (0, 0, 2.17)),
        ell("hat_crown", "hat-felt", (0.2, 0.19, 0.2), (0, 0, 2.25)),
        # Arms (left swings free; right holds the staff).
        cyl("arm_l", "coat", 0.085, 0.3, (0, 0.31, sh - 0.3), (-8, 0, 0)),
        ell("hand_l", "skin", (0.07, 0.06, 0.08), (0, 0.35, sh - 0.66)),
        cyl("arm_r", "coat", 0.085, 0.3, (0.06, -0.31, sh - 0.3), (8, -12, 0)),
        ell("hand_r", "skin", (0.07, 0.06, 0.08), (0.14, -0.35, sh - 0.64)),
        cyl("staff", "staff-wood", 0.035, 0.95, (0.16, -0.36, 1.05)),
        ell("staff_knob", "staff-wood", (0.06, 0.06, 0.08), (0.16, -0.36, 2.03)),
        # Coat tails behind, swinging with the walk.
        box("coat_tail", "coat", (0.05, 0.22, 0.26), (-0.3, 0, 0.92), (0, 12, 0)),
    ]
    walk = {
        "stride": 1.7,
        "bob": 0.07,
        "joints": [
            {"parts": ["leg_l", "boot_l"], "pivot": [0, 0.13, hip], "axis": [0, 1, 0],
             "amplitude_deg": 28},
            {"parts": ["leg_r", "boot_r"], "pivot": [0, -0.13, hip], "axis": [0, 1, 0],
             "amplitude_deg": 28, "phase": 0.5},
            {"parts": ["arm_l", "hand_l"], "pivot": [0, 0.31, sh], "axis": [0, 1, 0],
             "amplitude_deg": 24, "phase": 0.5},
            {"parts": ["arm_r", "hand_r", "staff", "staff_knob"], "pivot": [0, -0.31, sh],
             "axis": [0, 1, 0], "amplitude_deg": 9},
            {"parts": ["coat_tail"], "pivot": [-0.25, 0, 1.12], "axis": [0, 1, 0],
             "amplitude_deg": 8, "phase": 0.25},
        ],
    }
    return {"id": "wanderer", "parts": parts, "walk": walk}


if __name__ == "__main__":
    write("materials.json", library(surfaces=SURFACES))
    write("buildings.json", library(assets=[house(), terrace(), fence()]))
    write("nature.json", library(assets=[broadleaf_tree(), conifer(), grass_clump(), bush()]))
    write("props.json", library(assets=[lamp_post(), crate_stack()]))
    write("characters.json", library(assets=[wanderer()]))
