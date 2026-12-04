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


def lean_then_turn(lean, turn):
    """XYZ Euler degrees (the schema's `rotation_deg`, intrinsic X then Y
    then Z = Rx·Ry·Rz) for: tilt the part's +Z toward +X by `lean`, then
    turn it about the vertical by `turn`. Used for folds that follow a
    cone's slant at any angle round it."""
    a, b = math.radians(lean), math.radians(turn)
    ry = [[math.cos(a), 0, math.sin(a)], [0, 1, 0], [-math.sin(a), 0, math.cos(a)]]
    rz = [[math.cos(b), -math.sin(b), 0], [math.sin(b), math.cos(b), 0], [0, 0, 1]]
    m = [[sum(rz[i][k] * ry[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
    x = math.atan2(-m[1][2], m[2][2])
    y = math.asin(max(-1.0, min(1.0, m[0][2])))
    z = math.atan2(-m[0][1], m[0][0])
    return tuple(math.degrees(v) for v in (x, y, z))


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


# Cell background as a share of `lit` when a surface gives none. The core
# scales bg by the light reaching the surface, so shadowed cells stay dark
# while lit ones fill in: without it every glyph sits on black and dark
# parts (hats, roofs) read as holes against the lamp spill on the ground.
BG_SHARE = 0.15


def shade_hex(c, k):
    v = [int(c[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{min(255, int(x * k)):02x}" for x in v)


def surface(id, ramp, dark, lit, pattern=None, feature=None, variation=None,
            seed=None, anchor=None, emissive=None, bg=None, bg_share=BG_SHARE):
    if bg is None:
        bg = shade_hex(lit, bg_share)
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
    # Glyph families: each material owns a distinct brightest glyph, so the
    # top mark alone tells window (M), lamp glass (0), foliage (&/8), roof
    # shingle (A), timber (#), stone (=), cloth (X), legs (|) and hat (=/~)
    # apart; `@` is not used by any material.
    # Buildings
    surface("stone-plinth", ".,:;-=", "#100e0c", "#a88a68", bricks(0.7, 0.4),
            feature=0.4, variation=0.6, seed=11, anchor="world"),
    surface("timber-wall", ".:-=+*#", "#1a120a", "#d09458", rows(0.45),
            feature=0.45, variation=0.5, seed=12),
    # Staggered shingle courses (bricks), a cold blue-grey so the roof
    # separates from the dark green ground. Pattern sizes are chosen for
    # the scene zooms (~17-20 columns per unit): the core band-limits
    # texture below ~2.5 cells, so smaller courses and seams would fade.
    # Slate courses: short ramps without a heavy block glyph, so a lit
    # slope reads as courses of marks; three surfaces graded from eave
    # (dark, moss-tinted, wide courses) to ridge (narrow courses), used by
    # the course slabs in house_roof_trim().
    surface("roof-slate", " .,-~^", "#0a0e1c", "#5c6070", rows(0.42),
            feature=0.7, variation=0.7, seed=13),
    surface("roof-slate-fine", " .,'\"^", "#0a0e1c", "#666a7a", rows(0.3),
            feature=0.5, variation=0.6, seed=60),
    surface("roof-eave", " .,_=", "#080c10", "#465448", rows(0.5),
            feature=0.6, variation=0.6, seed=61),
    surface("trim-wood", ".:;!|I", "#120c08", "#86603e", rows(0.15),
            feature=0.25, variation=0.4, seed=14),
    surface("door-wood", ".:;|]", "#100a06", "#8a5e38", rows(0.12),
            feature=0.22, variation=0.5, seed=15),
    surface("arch-stone", ".:nN", "#14141c", "#c8bca4", NOISE,
            feature=0.3, variation=0.25, seed=18),
    # Arch head ring and keystone: pale, with a small warm floor so the
    # curve shows on the dark wall even outside the window spill.
    surface("arch-ring", ".:nN", "#4a4038", "#f4e8cc", NOISE,
            feature=0.2, variation=0.15, seed=19, emissive=0.18),
    surface("window-glow", "-=+HM", "#6a3a14", "#ffc778", NOISE,
            feature=0.3, variation=0.35, seed=16, emissive=1.0, bg="#2a1606"),
    surface("chimney-brick", ".:=+#", "#120c0c", "#8a4e40", bricks(0.3, 0.15),
            feature=0.2, variation=0.5, seed=17),
    # Ground and nature
    surface("grass-ground", " .,:;", "#060c0a", "#4a7450", STRANDS, bg_share=0.12,
            feature=0.35, variation=0.45, seed=21, anchor="world"),
    surface("path-stone", " .,:;-=+", "#0c0c10", "#a89c88", bricks(0.8, 0.55),
            feature=0.4, variation=0.55, seed=22, anchor="world"),
    surface("dirt", ".,:;", "#0c0a08", "#6a5640", NOISE,
            feature=0.4, variation=0.7, seed=23, anchor="world"),
    surface("bark", ".:|!lI", "#0c0806", "#6a4a30", rows(0.18),
            feature=0.2, variation=0.5, seed=24),
    surface("foliage", ".,;:*%&", "#040c06", "#4a8040", STRANDS,
            feature=0.3, variation=0.9, seed=25),
    surface("foliage-dark", ".,;:+%8", "#030805", "#2e6038", STRANDS,
            feature=0.3, variation=0.9, seed=26),
    surface("grass-blade", "',;/|\\", "#061008", "#6a9a48", STRANDS,
            feature=0.15, variation=0.8, seed=27),
    surface("flower", ".:*", "#200810", "#e07898", NOISE,
            feature=0.2, variation=0.4, seed=28),
    # Props
    surface("iron", ".:!|I", "#0a0c12", "#6a7080", NOISE,
            feature=0.2, variation=0.3, seed=31),
    surface("lamp-glass", "+*oO0", "#80501c", "#ffe0a0", NOISE,
            feature=0.15, variation=0.25, seed=32, emissive=1.0, bg="#3a2008"),
    surface("deck-wood", ".:-=#", "#100a06", "#9a7448", rows(0.35),
            feature=0.35, variation=0.5, seed=33, anchor="world"),
    surface("rail-wood", ".:!|", "#100a06", "#a07a50", NOISE,
            feature=0.2, variation=0.3, seed=34),
    # Character. Low variation on large cloth parts keeps the walking
    # figure from shimmering (object-anchored texture still shifts with the
    # pose); vertical ramps on legs and staff, horizontal on the hat.
    # Coat cloth: vertical strands (drape running down the skirt and over
    # the fold ridges) and a ramp of light strokes and curved marks, not a
    # dense block glyph, so lit cloth reads as fabric with creases.
    # content11: the top of the ramp is no longer one bracket glyph that
    # filled every lit area; a longer mixed ramp (texture at feature 0.09
    # is band-limited flat at scene zooms, so the ramp does the mixing)
    # and a higher `dark` (so brightness comes from colour while the tone,
    # and so the glyph, sits mid-ramp and turns with the curve).
    surface("coat", ".:;/xX", "#8a3c24", "#ffc094", STRANDS,
            feature=0.09, variation=0.45, seed=41),
    # Coat zones: darker side gores and fold valleys, seams and pocket
    # mouths, so the coat breaks into panels instead of one field.
    surface("coat-shade", ".i", "#4a1a0e", "#f08a5c", STRANDS,
            feature=0.09, variation=0.7, seed=62),
    surface("coat-seam", ".,_|", "#1a0804", "#8a4028", NOISE,
            feature=0.1, variation=0.2, seed=63),
    surface("button", ".oO", "#3a2808", "#ffd070", NOISE,
            feature=0.1, variation=0.1, seed=64, emissive=0.25),
    # Coat edging (hem, front edge, cuffs): pale braid on either coat.
    surface("coat-trim", ".:-=~", "#2a2010", "#e8d49c", NOISE,
            feature=0.1, variation=0.45, seed=58),
    # Inside of the coat, seen in the front slit.
    surface("coat-lining", " .:;", "#0a0404", "#5a2a20", NOISE,
            feature=0.1, variation=0.2, seed=59),
    surface("trousers", ".l", "#10141e", "#9cacd8", NOISE,
            feature=0.2, variation=0.45, seed=42),
    surface("boots", ".U", "#140c08", "#906a44", NOISE,
            feature=0.12, variation=0.4, seed=43),
    # Skin keeps a small warm floor (emissive) so heads and hands read on
    # the dark ground away from lamps; the face is a step brighter, as if
    # lit by the held lantern.
    surface("skin", ".:oe", "#5a3020", "#f4c49c", NOISE,
            feature=0.12, variation=0.15, seed=44, emissive=0.2),
    surface("face", ".:oe", "#6a3a24", "#ffd8b0", NOISE,
            feature=0.08, variation=0.35, seed=56, emissive=0.22),
    # Shadow the brim casts on the brow and eyes (a band across the top of
    # the face), so the face is not one flat lit plate under the hat.
    # Hair, cheek and hands (content12): dark hair that frames the face; a
    # brighter, pinker cheek mark; pale mitts so the hands show against the
    # sleeves and the coat; knee patches in a lighter trouser tone.
    surface("hair", ".,:;", "#0c0806", "#5a4030", NOISE,
            feature=0.1, variation=0.1, seed=68),
    surface("cheek", ".:oO", "#7a4030", "#ffb090", NOISE,
            feature=0.06, variation=0.1, seed=69, emissive=0.4),
    surface("glove", ".O", "#5a4a38", "#ffe8c0", NOISE,
            feature=0.08, variation=0.1, seed=70, emissive=0.3),
    surface("knee", ".:;l", "#1c2234", "#c4d0f0", NOISE,
            feature=0.1, variation=0.1, seed=71),
    surface("skin-shade", ".,:", "#1e0e08", "#7a4a34", NOISE,
            feature=0.1, variation=0.2, seed=67),
    surface("hat-felt", "-=+#", "#1a2414", "#a8c47e", NOISE,
            feature=0.2, variation=0.45, seed=45),
    # Pale felt edge of the brim: a ring that stays visible on dark ground
    # and against the warm pool (the brim top sits inside it).
    surface("hat-rim", ".=", "#3a3628", "#e8e0c0", NOISE,
            feature=0.2, variation=0.4, seed=55),
    surface("hat-band", ".-~", "#2a1a08", "#f0b850", NOISE,
            feature=0.1, variation=0.2, seed=46),
    surface("scarf", ".:~s", "#2a2008", "#f0d060", rows(0.06),
            feature=0.1, variation=0.3, seed=47),
    surface("canvas", ".:=o", "#1a160c", "#b8aa7c", rows(0.08),
            feature=0.12, variation=0.7, seed=48),
    # Held lantern: a deeper orange than the post-lamp glass, so it reads
    # warm on either figure even far from any lamp (the pale lamp-glass
    # read grey-white on the lamplighter).
    surface("lantern-flame", "+*oO0", "#a04810", "#ffa840", NOISE,
            feature=0.12, variation=0.2, seed=57, emissive=1.0, bg="#5a2806"),
    surface("staff-wood", ".:!|lI", "#1a1008", "#d0a070", rows(0.22),
            feature=0.5, variation=0.9, seed=49),
    # Sleeves: darker than the coat and a different ramp, so arms read as
    # separate strokes in front of the body.
    surface("sleeve", ".=)", "#3a140c", "#f08458", rows(0.1),
            feature=0.2, variation=0.2, seed=53),
    surface("sleeve-blue", ".=)", "#141c3a", "#88a4f0", rows(0.1),
            feature=0.2, variation=0.2, seed=54),
    surface("coat-blue", ".,:;!(/x)X(/xX", "#3c4a76", "#c8dcff", STRANDS,
            feature=0.09, variation=0.45, seed=51),
    surface("coat-blue-shade", ".:;/i", "#1a2444", "#94b0ec", STRANDS,
            feature=0.09, variation=0.7, seed=65),
    surface("coat-blue-seam", ".,_|", "#060a18", "#3a4a78", NOISE,
            feature=0.1, variation=0.2, seed=66),
    surface("hat-brown", "-=#", "#24160c", "#c09466", NOISE,
            feature=0.2, variation=0.45, seed=52),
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
    # Grille: mullion and transom just in front of the wall face, between
    # the wall carve (from n = -0.02) and the surround's carve (to -0.05).
    parts.append(box(f"{prefix}_mullion", "trim-wood", half_box(0.035, 0.012, (h + r) / 2),
                     place(0, -0.035, sill_z + (h + r) / 2)))
    parts.append(box(f"{prefix}_transom", "trim-wood", half_box(r, 0.012, 0.03),
                     place(0, -0.035, top)))
    # Pale stone surround standing proud of the wall: an arch-shaped band
    # (posts plus half-ring) 0.1 wide, so the opening reads as an arch and
    # not as a lit rectangle. The ring is a solid disc and box with the
    # opening carved out of them.
    k = 0.1
    parts.append(box(f"{prefix}_surround", "arch-stone", half_box(r + k, 0.02, h / 2 + k / 2),
                     place(0, -0.08, zc - k / 2)))
    # The half-ring over the head is wider and lighter than the posts, so
    # the curve is the brightest edge of the opening.
    parts.append(cyl(f"{prefix}_surround_top", "arch-ring", r + 1.4 * k, 0.02,
                     place(0, -0.08, top), rot_disc))
    parts.append(box(f"{prefix}_surround_cut", "arch-stone", half_box(r, 0.04, h / 2 + 0.01),
                     place(0, -0.09, zc), role="carve"))
    parts.append(cyl(f"{prefix}_surround_top_cut", "arch-stone", r, 0.04,
                     place(0, -0.09, top), rot_disc, role="carve"))
    # Sill sticking out of the wall.
    parts.append(box(f"{prefix}_sill", "trim-wood", half_box(r + 0.1, 0.1, 0.05),
                     place(0, -0.06, sill_z - 0.05)))
    return parts


# Main house dimensions (shared with assets/scenes/gen/scenes.py).
HOUSE_HX, HOUSE_HY, HOUSE_WALL = 2.8, 1.9, 3.6
# Front windows sit at x = ±HOUSE_WIN_X from the door.
HOUSE_WIN_X = 1.6
# Ridge height above the walls: ~38 degree pitch on taller walls, so the
# walls (windows, door, trim) and not the roof carry the house.
HOUSE_GABLE = 1.55
# Arched openings: sill, width and straight height below the half-round
# head. The straight part is short so the round head is a large share of
# the opening and reads as an arch, not a lit rectangle.
WIN_SILL, WIN_W, WIN_H = 1.0, 0.95, 1.0
DOOR_W, DOOR_H = 1.0, 1.45
# Roof overhang past the eaves and past the gable ends: short, so the roof
# does not spread over the wall below it.
ROOF_EAVE, ROOF_END = 0.32, 0.3


def roof_slabs(hx, hy, wall_h, gable, eave=ROOF_EAVE, end=ROOF_END, t=0.14):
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
        if sign < 0:
            # Fascia board along the front eave: a light line under the
            # shingle field.
            parts.append(box("eave_front", "trim-wood", (hx + end, 0.05, 0.11),
                             (0, ey + ny * 0.02, ez - 0.06), (rot_x, 0, 0)))
    return parts


def house():
    # Keep in step with HOUSE in assets/scenes/gen/scenes.py (collision box
    # 2*hx x 2*hy x wall_h, window light positions).
    hx, hy, wall_h = HOUSE_HX, HOUSE_HY, HOUSE_WALL
    gable = HOUSE_GABLE
    parts = [
        box("plinth", "stone-plinth", (hx + 0.12, hy + 0.12, 0.25), (0, 0, 0.25)),
        box("walls", "timber-wall", (hx, hy, wall_h / 2), (0, 0, wall_h / 2)),
        # Corner posts and a beam under the eaves (half-timbering).
        box("post_fl", "trim-wood", (0.1, 0.1, wall_h / 2), (-hx, -hy, wall_h / 2)),
        box("post_fr", "trim-wood", (0.1, 0.1, wall_h / 2), (hx, -hy, wall_h / 2)),
        box("post_bl", "trim-wood", (0.1, 0.1, wall_h / 2), (-hx, hy, wall_h / 2)),
        box("beam_front", "trim-wood", (hx, 0.08, 0.1), (0, -hy - 0.02, wall_h - 0.1)),
        # Steep gable roof: two slate slabs on the gable slopes, overhanging
        # the eaves and both gable ends.
        *roof_slabs(hx, hy, wall_h, gable),
        box("ridge", "trim-wood", (hx + ROOF_END + 0.05, 0.1, 0.07), (0, 0, wall_h + gable + 0.12)),
        # Chimney through the back slope.
        box("chimney", "chimney-brick", (0.28, 0.28, 1.1), (1.4, 0.9, wall_h + gable - 0.3)),
        # Cap raised on a glowing gap (chimney_glow in house_roof_trim).
        box("chimney_cap", "iron", (0.36, 0.36, 0.06), (1.4, 0.9, wall_h + gable + 1.0)),
    ]
    # Front (-Y): two arched windows either side of an arched door.
    for i, x in enumerate((-HOUSE_WIN_X, HOUSE_WIN_X)):
        parts += arched_opening(f"win{i}", x, -hy, WIN_SILL, WIN_W, WIN_H, 0.14, "window-glow")
        # Planter under each window: a trim box with a foliage mound and
        # flowers (plants layered against the wall).
        parts.append(box(f"planter{i}", "trim-wood", (0.55, 0.14, 0.09), (x, -hy - 0.16, 0.72)))
        parts.append(ell(f"plants{i}", "foliage", (0.5, 0.13, 0.12), (x, -hy - 0.17, 0.84)))
        # One flower row per planter (parts are capped at 64 per asset).
        parts.append(ell(f"bloom{i}", "flower", (0.36, 0.05, 0.05), (x, -hy - 0.25, 0.93)))
    door = arched_opening("door", 0.0, -hy, 0.5, DOOR_W, DOOR_H, 0.14, "door-wood")
    # The door has no sill; keep cuts, leaf and frame.
    parts += [p for p in door if not p["name"].endswith(("_sill", "_mullion", "_transom"))]
    parts.append(box("step", "stone-plinth", (0.7, 0.3, 0.12), (0, -hy - 0.3, 0.38)))
    # Door lantern glow (small warm transom over the door).
    # Side (-X): one tall arched window.
    parts += arched_opening("side", 0.0, -hx, WIN_SILL, WIN_W, WIN_H, 0.14, "window-glow",
                            facing="-x")
    # Round gable window in the -X gable end, under the overhang.
    parts.append(cyl("gable_cut", "trim-wood", 0.34, 0.1, (-hx + 0.08, 0, wall_h + 0.7),
                     (0, 90, 0), role="carve"))
    parts.append(cyl("gable_pane", "window-glow", 0.31, 0.05, (-hx + 0.2, 0, wall_h + 0.7),
                     (0, 90, 0), role="carve"))
    # The gable triangle wall itself (fills the roof's end under the
    # overhang so the gable reads as wall, not roof).
    parts.append(wedge("gable_wall", "timber-wall", (hx, hy, gable / 2),
                       (0, 0, wall_h + gable / 2)))
    return {"id": "steep-house", "parts": parts}


def house_roof_trim():
    """Roof detail for `steep-house`, a second asset with the SAME origin
    (scenes place it on the house's collision box): battens running down
    the front slope, two course lines across it, and a gabled dormer with
    an arched glowing window. Split out because the house is at the 64-part
    cap; together they break up the single shingle field."""
    hx, hy, wall_h, gable = HOUSE_HX, HOUSE_HY, HOUSE_WALL, HOUSE_GABLE
    eave, end, t = ROOF_EAVE, ROOF_END, 0.14
    theta = math.atan2(gable, hy)
    length = math.hypot(hy, gable) + eave + t
    dy, dz = math.cos(theta), math.sin(theta)      # eave -> ridge, front slope
    ny, nz = -math.sin(theta), math.cos(theta)     # outward normal
    ey, ez = -hy - eave * dy, wall_h - eave * dz   # eave edge of the underside
    rot = (math.degrees(theta), 0, 0)
    parts = []
    # Graduated slate courses on the front slope, laid like real slating:
    # a dark, heavy course at the eave, wide courses low down and narrower
    # ones toward the ridge (each surface has its own course height and
    # marks). Each course is a thin slab on the roof, its lower edge kicked
    # out a little, so every band ends in a lit lip with a shadow under it.
    lift = t + 0.025
    for i, (f0, f1, surf) in enumerate([(0.0, 0.2, "roof-eave"), (0.2, 0.47, "roof-slate"),
                                        (0.47, 0.74, "roof-slate"),
                                        (0.74, 0.98, "roof-slate-fine")]):
        fm, half = (f0 + f1) / 2, (f1 - f0) * length / 2
        parts.append(box(f"course{i}", surf, (hx + end - 0.02, half, 0.025),
                         (0, ey + dy * fm * length + ny * lift, ez + dz * fm * length + nz * lift),
                         (rot[0] + 3, 0, 0)))
    # Barge boards along both slopes of the camera-side (-X) gable end: a
    # pale edge that follows the slope and parts the roof from the gable
    # wall under it.
    by = ey + dy * length / 2 + ny * t / 2
    bz = ez + dz * length / 2 + nz * t / 2
    for name, sign in (("barge_f", 1), ("barge_b", -1)):
        parts.append(box(name, "trim-wood", (0.04, length / 2, 0.1),
                         (-hx - end - 0.02, sign * by, bz), (sign * rot[0], 0, 0)))
    # Two dormers on the front slope. Dormer size follows the slope: front
    # face at y_f, base just below the slope there (the window sill clears
    # the 0.14 roof slab), body height H so its cap stays under the ridge.
    y_f, H = -0.68 * hy, 0.78
    slope_z = lambda y: wall_h + gable * (1 + y / hy)
    for k, dx0 in enumerate((-1.45, 1.45)):
        dy0, dz0 = y_f + 0.6, slope_z(y_f) - 0.05
        dormer = [
            box(f"dormer{k}_body", "timber-wall", (0.62, 0.6, H / 2), (0, 0, H / 2)),
            wedge(f"dormer{k}_cap", "roof-slate-fine", (0.76, 0.66, 0.25), (0, 0.02, H + 0.25),
                  (0, 0, 90)),
            box(f"dormer{k}_ridge", "trim-wood", (0.05, 0.7, 0.04), (0, 0.02, H + 0.52)),
        ]
        dormer += arched_opening(f"dormer{k}_win", 0.0, -0.6, 0.26, 0.7, 0.1, 0.1,
                                 "window-glow")
        for p in dormer:
            o = p["offset"]
            p["offset"] = [round(o[0] + dx0, 4), round(o[1] + dy0, 4), round(o[2] + dz0, 4)]
        parts += dormer
    # Warm glow at the chimney mouth, just under the cap (chimney in
    # house(): centre (1.4, 0.9), top at wall_h + gable + 0.8).
    ctop = wall_h + gable + 0.8
    parts.append(box("chimney_glow", "lamp-glass", (0.26, 0.26, 0.07), (1.4, 0.9, ctop + 0.07)))
    # Keystones over the front arches and the side window (the house asset
    # is at the part cap; this twin shares its origin).
    for i, x in enumerate((-HOUSE_WIN_X, HOUSE_WIN_X)):
        parts.append(box(f"key{i}", "arch-ring", (0.08, 0.05, 0.1),
                         (x, -hy - 0.09, WIN_SILL + WIN_H + WIN_W / 2 + 0.12)))
    parts.append(box("key_door", "arch-ring", (0.09, 0.05, 0.11),
                     (0, -hy - 0.09, 0.5 + DOOR_H + DOOR_W / 2 + 0.13)))
    parts.append(box("key_side", "arch-ring", (0.05, 0.08, 0.1),
                     (-hx - 0.09, 0, WIN_SILL + WIN_H + WIN_W / 2 + 0.12)))
    parts += side_wall_detail(hx, hy, wall_h)
    return {"id": "steep-house-roof", "parts": parts}


def side_wall_detail(hx, hy, wall_h):
    """Breaks up the -X side wall (the one a turned house shows the camera
    whole): a stone base band, a timber string course and four posts
    (half-timbering), and two shuttered glowing windows either side of the
    arched side window, each with a sill, a head board and a planter. All
    stand just proud of the wall: they belong to the decor twin, whose
    carves could not cut the house's own wall."""
    x0 = -hx - 0.03          # just outside the wall face
    parts = [
        box("side_base", "stone-plinth", (0.04, hy + 0.1, 0.24), (x0 - 0.01, 0, 0.72)),
        box("side_course", "trim-wood", (0.05, hy + 0.1, 0.06), (x0 - 0.02, 0, 2.55)),
    ]
    for i, y in enumerate((-2.0, -0.85, 0.85, 2.0)):
        parts.append(box(f"side_post{i}", "trim-wood", (0.04, 0.07, (wall_h - 0.96) / 2),
                         (x0 - 0.01, y, 0.96 + (wall_h - 0.96) / 2)))
    for i, y in enumerate((-1.43, 1.43)):
        zc = 1.65
        parts += [
            box(f"side_win{i}", "window-glow", (0.02, 0.24, 0.34), (x0, y, zc)),
            box(f"side_bar{i}", "trim-wood", (0.03, 0.025, 0.34), (x0 - 0.02, y, zc)),
            box(f"side_sill{i}", "trim-wood", (0.08, 0.32, 0.04), (x0 - 0.04, y, zc - 0.38)),
            box(f"side_head{i}", "trim-wood", (0.05, 0.32, 0.05), (x0 - 0.02, y, zc + 0.39)),
            box(f"side_shut{i}a", "door-wood", (0.03, 0.1, 0.36), (x0 - 0.01, y - 0.36, zc)),
            box(f"side_shut{i}b", "door-wood", (0.03, 0.1, 0.36), (x0 - 0.01, y + 0.36, zc)),
            box(f"side_planter{i}", "trim-wood", (0.12, 0.34, 0.08), (x0 - 0.12, y, 1.1)),
            ell(f"side_plants{i}", "foliage", (0.12, 0.34, 0.12), (x0 - 0.13, y, 1.22)),
        ]
    return parts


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


def well():
    """Stone well: round wall with a dark shaft, two posts, a small pitched
    roof and a hanging bucket. ~2.3 tall, 1.5 across."""
    return {"id": "well", "parts": [
        cyl("ring", "stone-plinth", 0.7, 0.35, (0, 0, 0.35)),
        cyl("shaft", "iron", 0.5, 0.3, (0, 0, 0.45), role="carve"),
        cyl("lip", "arch-stone", 0.74, 0.04, (0, 0, 0.72)),
        box("post0", "trim-wood", (0.06, 0.06, 0.8), (-0.62, 0, 1.1)),
        box("post1", "trim-wood", (0.06, 0.06, 0.8), (0.62, 0, 1.1)),
        cyl("axle", "trim-wood", 0.05, 0.62, (0, 0, 1.6), (0, 90, 0)),
        wedge("roof", "trim-wood", (0.72, 0.45, 0.22), (0, 0, 2.12)),
        cyl("rope", "rail-wood", 0.015, 0.25, (0, 0, 1.33)),
        cyl("bucket", "deck-wood", 0.13, 0.1, (0, 0, 1.0)),
    ]}


def barrel():
    """Upright barrel with two iron hoops."""
    return {"id": "barrel", "parts": [
        cyl("body", "door-wood", 0.3, 0.42, (0, 0, 0.42)),
        ell("belly", "door-wood", (0.34, 0.34, 0.3), (0, 0, 0.42)),
        cyl("hoop0", "iron", 0.345, 0.025, (0, 0, 0.2)),
        cyl("hoop1", "iron", 0.345, 0.025, (0, 0, 0.66)),
        cyl("lid", "deck-wood", 0.28, 0.015, (0, 0, 0.85)),
    ]}


def bench():
    """Plank bench along X on two legs."""
    return {"id": "bench", "parts": [
        box("seat", "deck-wood", (0.7, 0.2, 0.04), (0, 0, 0.45)),
        box("leg0", "trim-wood", (0.05, 0.18, 0.21), (-0.55, 0, 0.21)),
        box("leg1", "trim-wood", (0.05, 0.18, 0.21), (0.55, 0, 0.21)),
        box("back", "rail-wood", (0.7, 0.03, 0.12), (0, 0.18, 0.75)),
        box("back_post0", "rail-wood", (0.04, 0.03, 0.2), (-0.55, 0.18, 0.62)),
        box("back_post1", "rail-wood", (0.04, 0.03, 0.2), (0.55, 0.18, 0.62)),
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
def walker_rig(id, coat="coat", hat="hat-felt", sleeve="sleeve"):
    """Original traveller rig: wide-brim hat with band, knee-length coat
    with fold rows and tails, scarf, bedroll pack, legs and boots below the
    hem, sleeves and hands, and a tall staff in the right hand with a small
    lantern hanging from a hook on its outer side (the held item), clear of
    the face. Faces +X; left is +Y.
    ~2.4 units tall. `coat`/`hat` pick the surfaces, so the same rig gives
    differently dressed characters."""
    hip = 0.95
    sh = 1.72
    shade, seam = f"{coat}-shade", f"{coat}-seam"
    parts = [
        # Legs, boot shafts and rounded boots (each leg joint moves all
        # three). Legs are thin and apart so two strokes show below the hem.
        cyl("leg_l", "trousers", 0.075, 0.4, (0, 0.17, hip - 0.42)),
        ell("knee_l", "knee", (0.1, 0.085, 0.07), (0.03, 0.17, 0.62)),
        cyl("shaft_l", "boots", 0.095, 0.07, (0, 0.17, 0.2)),
        ell("boot_l", "boots", (0.16, 0.085, 0.075), (0.06, 0.17, 0.075)),
        cyl("leg_r", "trousers", 0.075, 0.4, (0, -0.17, hip - 0.42)),
        ell("knee_r", "knee", (0.1, 0.085, 0.07), (0.03, -0.17, 0.62)),
        cyl("shaft_r", "boots", 0.095, 0.07, (0, -0.17, 0.2)),
        ell("boot_r", "boots", (0.16, 0.085, 0.075), (0.06, -0.17, 0.075)),
        # Coat: a skirt flaring from a narrow belted waist to a wide hem
        # (cone), a rounder chest above it, and rounded shoulder caps.
        cone("coat_skirt", coat, 0.42, 0.4, (0, 0, 1.18)),
        # Torso narrower across (y 0.22) than the shoulder caps, so the
        # shoulders round out over the arms and a gap shows by each sleeve.
        ell("torso", coat, (0.2, 0.22, 0.3), (0, 0, 1.5)),
        ell("shoulder_l", coat, (0.12, 0.11, 0.09), (0, 0.25, 1.72)),
        ell("shoulder_r", coat, (0.12, 0.11, 0.09), (0, -0.25, 1.72)),
        ell("collar", shade, (0.17, 0.19, 0.05), (0, 0, 1.74)),
        cyl("belt", "hat-band", 0.2, 0.055, (0, 0, 1.25)),
        box("buckle", "button", (0.02, 0.05, 0.045), (0.205, 0, 1.25)),
        # Three buttons beside the front edge.
        ell("button0", "button", (0.03, 0.03, 0.03), (0.172, 0.12, 1.4)),
        ell("button2", "button", (0.03, 0.03, 0.03), (0.159, 0.12, 1.64)),
        # Pale hem band standing just proud of the skirt's lower edge, and
        # the coat's front edge: a thin band that follows the chest curve,
        # off the middle (the coat closes to one side).
        cyl("hem", "coat-trim", 0.44, 0.03, (0, 0, 0.8)),
        ell("front_edge", "coat-trim", (0.206, 0.03, 0.29), (0, 0.07, 1.5)),
        # Front opening of the skirt: a carved slit whose walls show the
        # dark lining (cuts only the coat; the legs swing inside x < 0.24).
        box("slit", "coat-lining", (0.12, 0.04, 0.27), (0.38, 0, 1.01), role="carve"),
        # Bedroll pack on the back (-X), lying along Y.
        cyl("pack", "canvas", 0.08, 0.14, (-0.25, 0, 1.5), (90, 0, 0)),
        # Scarf and head.
        cyl("scarf", "scarf", 0.17, 0.06, (0.0, 0, 1.79)),
        box("scarf_tail", "scarf", (0.03, 0.07, 0.16), (0.16, 0.08, 1.62), (0, -10, 0)),
        # Head below the brim: a skull, a face plate pushed forward under the
        # brim's front edge, nose and chin, all on lit skin, so a head shape
        # shows between hat and scarf from the high camera.
        ell("head", "skin", (0.16, 0.15, 0.21), (0.04, 0, 2.0)),
        ell("face", "face", (0.08, 0.12, 0.13), (0.13, 0, 1.97)),
        ell("nose", "face", (0.045, 0.035, 0.04), (0.22, 0, 1.98)),
        ell("chin", "skin", (0.07, 0.09, 0.05), (0.12, 0, 1.85)),
        # Dark hair at the back and sides of the head (shows under the
        # brim and at the nape), and a lit cheek on each side of the face.
        ell("hair", "hair", (0.15, 0.16, 0.17), (-0.05, 0, 2.03)),
        ell("cheek_l", "cheek", (0.04, 0.045, 0.035), (0.185, 0.085, 1.92)),
        ell("cheek_r", "cheek", (0.04, 0.045, 0.035), (0.185, -0.085, 1.92)),
        ell("brim_shadow", "skin-shade", (0.07, 0.13, 0.05), (0.16, 0, 2.06)),
        # Brimmed hat: a flat ellipsoid brim, so its edge is rounded and
        # its shading turns with the curve (pale rim, felt top inside it),
        # band, and a crown pinched by a carved dent along the top.
        ell("hat_brim", "hat-rim", (0.34, 0.32, 0.035), (0.0, 0, 2.25), (0, -8, 0)),
        ell("hat_brim_top", hat, (0.28, 0.26, 0.03), (0.0, 0, 2.27), (0, -8, 0)),
        cyl("hat_band", "hat-band", 0.16, 0.035, (0, 0, 2.31)),
        ell("hat_crown", hat, (0.15, 0.14, 0.17), (0, 0, 2.4)),
        ell("hat_dent", hat, (0.04, 0.11, 0.05), (0, 0, 2.58), role="carve"),
        # Sleeves, cuffs and mitten hands with a thumb (left swings free,
        # clear of the chest; right holds the staff).
        cyl("arm_l", sleeve, 0.085, 0.3, (0, 0.37, sh - 0.31), (8, 0, 0)),
        cyl("cuff_l", "coat-trim", 0.095, 0.035, (0, 0.41, 1.13), (8, 0, 0)),
        ell("hand_l", "glove", (0.085, 0.075, 0.1), (0, 0.42, 1.03)),
        ell("thumb_l", "glove", (0.03, 0.025, 0.04), (0.06, 0.4, 1.07)),
        # Right arm held out to the side; the staff stands in that hand,
        # level with the body (x ≈ 0) and well outside the torso (|y| 0.55),
        # its top leaning out, so from the 45° camera it reads as a stroke
        # beside the figure instead of a line down the coat's middle.
        cyl("arm_r", sleeve, 0.085, 0.3, (0.0, -0.43, sh - 0.3), (-16, -3, 0)),
        cyl("cuff_r", "coat-trim", 0.095, 0.035, (-0.01, -0.51, 1.16), (-16, -3, 0)),
        ell("hand_r", "glove", (0.085, 0.075, 0.1), (-0.02, -0.52, sh - 0.62)),
        ell("thumb_r", "glove", (0.03, 0.025, 0.04), (0.05, -0.5, 1.13)),
        cyl("staff", "staff-wood", 0.045, 1.0, (-0.02, -0.56, 1.08), (7, 0, 0)),
        ell("staff_knob", "staff-wood", (0.07, 0.07, 0.08), (-0.02, -0.69, 2.08)),
        box("staff_hook", "iron", (0.02, 0.1, 0.02), (-0.02, -0.79, 2.0)),
        box("lantern", "lantern-flame", (0.07, 0.07, 0.09), (-0.02, -0.89, 1.84)),
        box("lantern_cap", "iron", (0.09, 0.09, 0.02), (-0.02, -0.89, 1.95)),
        # Coat tail behind, swinging with the walk: a rounded flap.
        ell("coat_tail", shade, (0.05, 0.2, 0.26), (-0.32, 0, 1.0), (0, 12, 0)),
    ]
    # Folds: rounded ridges lying on the skirt along its slant, sunk half
    # into it, so the cloth shading turns across each one (light side,
    # dark side) instead of filling the skirt with one tone. None at the
    # front slit (azimuth 0) or the tail (180).
    slant = math.degrees(math.atan2(0.42, 0.8))

    def skirt_r(z):
        return 0.42 * (1 - (z - 0.78) / 0.8)

    for i, az in enumerate((35, -35, 85, -85, 165, -165)):
        r = skirt_r(1.0) - 0.01
        a = math.radians(az)
        # The side folds (±85) are in the shade cloth: darker side panels.
        surf = shade if abs(az) in (85, 165) else coat
        parts.append(ell(f"fold{i}", surf, (0.045, 0.045, 0.24),
                         (r * math.cos(a), r * math.sin(a), 1.0), lean_then_turn(-slant, az)))
    # Side seams between the front and back panels.
    for i, az in enumerate((112, -112)):
        r = skirt_r(1.08) - 0.004
        a = math.radians(az)
        parts.append(ell(f"seam{i}", seam, (0.018, 0.018, 0.34),
                         (r * math.cos(a), r * math.sin(a), 1.08), lean_then_turn(-slant, az)))
    # Hip pockets: a dark flap with a seam line under it, on each front side.
    for i, az in enumerate((58, -58)):
        a = math.radians(az)
        r = skirt_r(1.1)
        rot = lean_then_turn(-slant, az)
        parts.append(box(f"pocket_flap{i}", shade, (0.03, 0.1, 0.035),
                         (r * math.cos(a), r * math.sin(a), 1.1), rot))
        r = skirt_r(1.055)
        parts.append(box(f"pocket_mouth{i}", seam, (0.02, 0.1, 0.012),
                         (r * math.cos(a), r * math.sin(a), 1.055), rot))
    walk = {
        "stride": 1.7,
        "bob": 0.08,
        "joints": [
            {"parts": ["leg_l", "knee_l", "shaft_l", "boot_l"], "pivot": [0, 0.17, hip],
             "axis": [0, 1, 0], "amplitude_deg": 36},
            {"parts": ["leg_r", "knee_r", "shaft_r", "boot_r"], "pivot": [0, -0.17, hip],
             "axis": [0, 1, 0], "amplitude_deg": 36, "phase": 0.5},
            {"parts": ["arm_l", "cuff_l", "hand_l", "thumb_l"], "pivot": [0, 0.34, sh],
             "axis": [0, 1, 0], "amplitude_deg": 34, "phase": 0.5},
            {"parts": ["arm_r", "cuff_r", "hand_r", "thumb_r", "staff", "staff_knob",
                       "staff_hook", "lantern", "lantern_cap"], "pivot": [0, -0.34, sh],
             "axis": [0, 1, 0],
             "amplitude_deg": 14},
            {"parts": ["coat_tail"], "pivot": [-0.25, 0, 1.2], "axis": [0, 1, 0],
             "amplitude_deg": 12, "phase": 0.25},
        ],
    }
    return scaled({"id": id, "parts": parts, "walk": walk}, CHARACTER_SCALE)


# Uniform scale of the character rig: 1.1 makes it ~2.65 units tall, so
# legs, sleeves, hat brim and the held lantern span whole cells at the
# default scene zoom.
CHARACTER_SCALE = 1.2


def scaled(asset, k):
    """Copy of `asset` with every length (offsets, extents, pivots, stride,
    bob) multiplied by `k`."""
    a = json.loads(json.dumps(asset))
    for p in a["parts"]:
        p["offset"] = [round(v * k, 4) for v in p["offset"]]
        sh = p["shape"]
        for key in ("half", "radii"):
            if key in sh:
                sh[key] = [round(v * k, 4) for v in sh[key]]
        for key in ("radius", "half_height"):
            if key in sh:
                sh[key] = round(sh[key] * k, 4)
    if "walk" in a:
        w = a["walk"]
        w["stride"] = round(w["stride"] * k, 4)
        w["bob"] = round(w["bob"] * k, 4)
        for j in w["joints"]:
            j["pivot"] = [round(v * k, 4) for v in j["pivot"]]
    return a


if __name__ == "__main__":
    write("materials.json", library(surfaces=SURFACES))
    write("buildings.json", library(assets=[house(), house_roof_trim(), terrace(), fence()]))
    write("nature.json", library(assets=[broadleaf_tree(), conifer(), grass_clump(), bush()]))
    write("props.json", library(assets=[lamp_post(), crate_stack(), well(), barrel(), bench()]))
    write("characters.json", library(assets=[
        walker_rig("wanderer"),
        walker_rig("lamplighter", coat="coat-blue", hat="hat-brown", sleeve="sleeve-blue"),
    ]))
