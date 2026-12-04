#!/usr/bin/env python3
"""Generates the schema-v2 sample scenes in assets/scenes/.

Run from the repository root:  python3 assets/scenes/gen/scenes.py
The JSON it writes is the committed scene data; this script keeps the lamp
on/off/blocked variants in step with their base layout. Both layouts use
only the shared libraries under assets/models/ (plus scene-local ground
and path slabs), the same schema and the same engine API: nothing in the
engine knows these scene names. Python standard library only.
"""

import copy
import json
import os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")

USES = [
    "../models/materials.json",
    "../models/buildings.json",
    "../models/nature.json",
    "../models/props.json",
    "../models/characters.json",
]

# Character collision box (asset origin = bottom centre of this box).
WALKER = (0.55, 0.55, 2.6)
LAMP = (0.36, 0.36, 3.1)
# Light position relative to a lamp-post base: just under the lantern cage
# and off the pole. Shadow rays start at lit surfaces and end at the light
# (light.rs self-shadow rule), so a light inside the solid glass would be
# blocked by its own housing.
LANTERN_OFFSET = (0.14, -0.14, 2.2)


def scene_base(name, seed, world_min, world_max, camera, ambient, frame=(240, 68)):
    return {
        "schema": "omni-scene",
        "version": 2,
        "name": name,
        "seed": seed,
        "world": {"min": list(world_min), "max": list(world_max)},
        # v1 fields stay required; every entity here draws a visual asset,
        # so the single face material is never shown.
        "palette": ["#04050a", "#ffffff"],
        "materials": [
            {"id": "none", "top": {"glyph": "#", "fg": 1, "bg": 0},
             "side_x": {"glyph": "#", "fg": 1, "bg": 0},
             "side_y": {"glyph": "#", "fg": 1, "bg": 0}}
        ],
        "camera": camera,
        "frame": {"width": frame[0], "height": frame[1],
                  "background": {"glyph": " ", "fg": 0, "bg": 0}},
        "uses": USES,
        "assets": [],
        "ambient": ambient,
        "lights": [],
        "entities": [],
    }


def slab(scene, id, surface, centre, half, top=0.0, depth=0.3):
    """Scene-local flat slab (ground, path) as a decor entity + asset."""
    scene["assets"].append({"id": id, "parts": [
        {"shape": {"type": "box", "half": [half[0], half[1], depth / 2]},
         "surface": surface, "offset": [0, 0, depth / 2]}]})
    scene["entities"].append({
        "id": id, "material": "none",
        "min": [centre[0] - half[0], centre[1] - half[1], top - depth],
        "max": [centre[0] + half[0], centre[1] + half[1], top],
        "kind": "decor", "visual": {"asset": id}})


def place(scene, id, asset, centre, size, z0=0.0, yaw=0, kind="solid", motion=None):
    """Entity whose collision box is `size` centred on `centre` (XY) from z0."""
    e = {"id": id, "material": "none",
         "min": [round(centre[0] - size[0] / 2, 4), round(centre[1] - size[1] / 2, 4), z0],
         "max": [round(centre[0] + size[0] / 2, 4), round(centre[1] + size[1] / 2, 4),
                 z0 + size[2]],
         "kind": kind, "visual": {"asset": asset}}
    if yaw:
        e["visual"]["yaw_deg"] = yaw
    if motion:
        e["motion"] = motion
    scene["entities"].append(e)


def lamp(scene, id, centre, intensity=1.8, radius=6.5, enabled=True, pool=0.0):
    """Lamp post plus its lantern light. `pool` > 0 adds a low, short,
    unshadowed warm light (`<id>-pool`) just above the ground at the post,
    so the lit patch on the path and grass reads at night; the lantern
    light alone spreads thin over its whole radius."""
    place(scene, id, "lamp-post", centre, LAMP)
    scene["lights"].append({"id": id, "pos": [centre[0] + LANTERN_OFFSET[0], centre[1] + LANTERN_OFFSET[1],
                                    LANTERN_OFFSET[2]],
                            "color": "#ffb060", "intensity": intensity, "radius": radius,
                            "enabled": enabled})
    if pool:
        scene["lights"].append({"id": f"{id}-pool",
                                "pos": [centre[0] + 0.3, centre[1] - 0.3, 1.2],
                                "color": "#ffa448", "intensity": pool, "radius": 3.6,
                                "shadows": False, "enabled": enabled})


# World bounds and the cold ambient shared by both v2 layouts.
WORLD_MIN, WORLD_MAX = (-14, -14, -1), (30, 30, 10)
AMBIENT = {"color": "#56689e", "intensity": 0.45}


def moon(scene, pos=(-14.0, -6.0, 26.0), intensity=1.25, radius=70.0):
    """Cold, far, shadowing light from the camera's left: separates roof
    slopes and walls from the ground by facing (N·L) and casts long cold
    shadows. Falloff over 70 units keeps it near-uniform across a scene."""
    scene["lights"].append({"id": "moon", "pos": list(pos), "color": "#8aa4ff",
                            "intensity": intensity, "radius": radius})


def fill(scene, id, pos, intensity=1.3, radius=3.2):
    """Warm rim/fill light at figure height on the camera side of a
    figure's path: it lights the figure's camera-facing side more than the
    ground round it (which it meets at a grazing angle), so walkers read
    at least as bright as their surroundings. Unshadowed, so the figure's
    own lantern and staff do not cut it."""
    scene["lights"].append({"id": id, "pos": list(pos), "color": "#ffc488",
                            "intensity": intensity, "radius": radius, "shadows": False})


def window_light(scene, id, pos, intensity=1.0, radius=3.0):
    scene["lights"].append({"id": id, "pos": list(pos), "color": "#ffa850",
                            "intensity": intensity, "radius": radius})


def walker(scene, points, speed=1.25, yaw=0):
    """The wanderer on a looped waypoint path (points are box min corners)."""
    p0 = points[0]
    centre = (p0[0] + WALKER[0] / 2, p0[1] + WALKER[1] / 2)
    place(scene, "wanderer", "wanderer", centre, WALKER, yaw=yaw,
          motion={"type": "waypoints", "points": [[p[0], p[1], 0.0] for p in points],
                  "speed": speed, "looped": True})


def grass(scene, prefix, spots):
    for i, (x, y) in enumerate(spots):
        place(scene, f"{prefix}{i}", "grass-clump", (x, y), (0.5, 0.5, 0.35), kind="decor")


# Main house collision box and window positions; keep in step with
# HOUSE_* in assets/models/gen/models.py.
HOUSE = (5.6, 3.8, 3.6)
HOUSE_WIN_X = 1.6


def house(scene, id, centre, yaw=0, spill=1.0, windows=("win-left", "win-right", "win-side")):
    """The steep-house asset plus a warm PointLight just outside each
    glowing window, rotated with the house (asset front faces -Y)."""
    import math
    hx, hy = HOUSE[0] / 2, HOUSE[1] / 2
    # Collision box: the axis-aligned box round the turned footprint.
    ca, sa = abs(math.cos(math.radians(yaw))), abs(math.sin(math.radians(yaw)))
    size = (round(2 * (hx * ca + hy * sa), 3), round(2 * (hx * sa + hy * ca), 3), HOUSE[2])
    place(scene, id, "steep-house", centre, size, yaw=yaw)
    c, s_ = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    for name, (lx, ly, lz) in [("win-left", (-HOUSE_WIN_X, -hy - 0.5, 1.65)),
                               ("win-right", (HOUSE_WIN_X, -hy - 0.5, 1.65)),
                               ("win-side", (-hx - 0.5, 0.0, 1.65))]:
        if name not in windows:
            continue
        window_light(scene, f"{id}-{name}",
                     (round(centre[0] + c * lx - s_ * ly, 3),
                      round(centre[1] + s_ * lx + c * ly, 3), lz), intensity=spill)
    # Roof battens, course lines and dormer: a decor twin of the house box
    # (same origin), since the house asset is at the 64-part cap.
    place(scene, f"{id}-roof", "steep-house-roof", centre, size, yaw=yaw, kind="decor")


def edged_path(scene, id, centre, half, along="x"):
    """Paved strip with low stone curbs on its two long edges, so a long
    path run has an outline instead of fading into the grass."""
    slab(scene, id, "path-stone", centre, half, top=0.02, depth=0.1)
    k = 0.07
    for side, sgn in (("a", -1), ("b", 1)):
        if along == "x":
            c2, h2 = (centre[0], centre[1] + sgn * (half[1] + k)), (half[0], k)
        else:
            c2, h2 = (centre[0] + sgn * (half[0] + k), centre[1]), (k, half[1])
        slab(scene, f"{id}-curb-{side}", "stone-plinth", c2, h2, top=0.09, depth=0.16)


def patches(scene, prefix, spots, surface="dirt"):
    """Flat low patches (worn earth, flagstones) breaking up the ground."""
    for i, (x, y, hx, hy) in enumerate(spots):
        slab(scene, f"{prefix}{i}", surface, (x, y), (hx, hy), top=0.015, depth=0.06)


def lantern_lane():
    """Night lane, framed tight: a steep-roofed house with warm arched
    windows and planters, a railed terrace beside it, a rail along the
    lane in front, trees behind and plants in front (four depth layers),
    two lamp posts; the wanderer walks a loop past the door lamp."""
    s = scene_base(
        "lantern-lane", 1203, WORLD_MIN, WORLD_MAX,
        {"target": [6.8, 7.5, 2.45], "yaw_deg": 45, "pitch_deg": 30, "zoom": 17.5,
         "char_aspect": 2},
        AMBIENT, frame=(240, 96))
    moon(s)
    # Ground wide enough to fill the whole default frame (no black margin
    # round a ground diamond).
    slab(s, "ground", "grass-ground", (7, 8), (20, 20))
    edged_path(s, "path-door", (6, 5.9), (0.7, 1.9), along="y")
    edged_path(s, "path-lane", (6.5, 3.4), (7.5, 0.7))
    patches(s, "patch-", [(2.0, 2.0, 0.9, 0.5), (12.6, 3.0, 0.7, 0.4), (0.4, 8.6, 0.6, 0.8),
                          (13.8, 6.4, 0.5, 0.6), (8.6, 1.0, 0.8, 0.35)])
    # Worn earth round the door and west lamps: warm light reads on the
    # paler dirt where it barely tints the dark grass.
    patches(s, "worn-", [(7.7, 6.3, 0.9, 0.75), (2.5, 4.9, 1.1, 0.8)])
    patches(s, "flag-", [(4.2, 4.6, 0.22, 0.18), (8.2, 5.0, 0.2, 0.2), (3.0, 8.2, 0.2, 0.16),
                         (12.2, 5.2, 0.18, 0.2)], surface="stone-plinth")
    # Layer 2: house (front -Y face at y = 7.8) and the terrace beside it.
    # The side window keeps its glow but not its spill light: the scene
    # is at the 8-light cap and the two lamp ground pools need the slots.
    house(s, "house", (6.0, 9.7), windows=("win-left", "win-right"))
    place(s, "terrace", "terrace", (10.5, 8.9), (3.2, 2.2, 1.65))
    place(s, "crates", "crate-stack", (12.6, 7.2), (0.9, 0.9, 1.7))
    # Layer 1 (behind): trees and a pine.
    place(s, "tree-west", "broadleaf-tree", (1.6, 12.6), (0.4, 0.4, 2.2))
    place(s, "tree-east", "broadleaf-tree", (11.0, 12.6), (0.4, 0.4, 2.2))
    place(s, "pine-0", "conifer", (13.4, 10.4), (0.3, 0.3, 1.0))
    # Layer 3: lamps, bushes, grass around the paths.
    lamp(s, "lamp-door", (7.5, 6.5), pool=1.6)
    lamp(s, "lamp-lane", (10.9, 4.4), intensity=1.6, radius=5.5)
    lamp(s, "lamp-west", (2.4, 4.4), intensity=1.4, radius=5.0, pool=2.0)
    place(s, "bush-0", "bush", (2.8, 7.3), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-1", "bush", (8.8, 6.8), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-2", "bush", (11.9, 5.4), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-3", "bush", (1.0, 6.2), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-4", "bush", (3.4, 4.9), (1.0, 0.8, 0.7), kind="decor")
    grass(s, "grass-", [(3.7, 5.9), (3.2, 5.6), (9.4, 5.6), (11.2, 6.2), (1.2, 6.2),
                         (4.2, 2.2), (8.8, 2.0), (0.6, 9.4), (13.6, 8.6), (6.9, 4.7)])
    # Fill for the dark empty corners of the default and close-up views:
    # pines and a tree behind the house's left side (top-left sky), pines
    # behind the terrace (terrace view, upper right), and a well with a
    # bench, barrels and bushes on the ground in front of the lane (lower
    # right).
    for i, (x, y) in enumerate(((4.4, 13.8), (6.2, 15.4), (14.6, 12.2), (15.8, 9.6),
                                (15.4, 7.6))):
        place(s, f"pine-{i + 1}", "conifer", (x, y), (0.3, 0.3, 1.0))
    place(s, "well", "well", (6.4, 1.2), (1.5, 1.5, 2.3))
    place(s, "bench", "bench", (3.4, 2.3), (1.4, 0.45, 0.9))
    for i, (x, y) in enumerate(((13.4, 8.4), (8.4, 1.6), (9.0, 0.8))):
        place(s, f"barrel-{i}", "barrel", (x, y), (0.7, 0.7, 0.86))
    place(s, "bush-5", "bush", (5.0, 0.6), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-6", "bush", (10.0, 1.6), (1.0, 0.8, 0.7), kind="decor")
    grass(s, "grass-x", [(7.8, 0.6), (4.4, 1.2), (14.2, 4.6)])
    # Layer 4 (front): a rail along the near side of the lane.
    for i, x in enumerate((7.9, 9.9)):
        place(s, f"fence-{i}", "fence", (x, 2.5), (2.0, 0.12, 0.9))
    # Loop: door path down (facing the camera), along the lane, up beside
    # the terrace and back to the door, passing the door lamp's pool.
    # Rim/fill lights along the walker's loop (camera side, chest height).
    for i, pos in enumerate([(4.9, 5.6, 1.7), (5.6, 2.4, 1.7), (8.8, 2.4, 1.7), (8.6, 5.0, 1.7)]):
        fill(s, f"fill-{i}", pos)
    walker(s, [(5.75, 6.9), (5.75, 3.2), (9.6, 3.2), (9.6, 5.6), (6.5, 5.6),
               (6.5, 6.9)], speed=1.1, yaw=-90)
    return s


def lamp_variants(base):
    """Same layout and camera: the door lamp off, and blocked by crates."""
    off = copy.deepcopy(base)
    off["name"] = base["name"] + "-lamp-off"
    for l in off["lights"]:
        if l["id"] in ("lamp-door", "lamp-door-pool"):
            l["enabled"] = False
    blocked = copy.deepcopy(base)
    blocked["name"] = base["name"] + "-lamp-blocked"
    # A crate stack right beside the lamp, between it and the house front.
    place(blocked, "blocker", "crate-stack", (7.5, 7.2), (0.8, 0.6, 1.7))
    return off, blocked


# ------------------------------------------------------------- layout B
def hill_corner():
    """Second layout from the same libraries: two houses at a corner (one
    turned to face -X) round a paved square with one lamp, a terrace, a
    tree and pines behind; the wanderer walks a loop round the square and a
    second character, the lamplighter, is `controlled` (moved by
    `set_input` / the desktop IJKL keys)."""
    s = scene_base(
        "hill-corner", 4401, WORLD_MIN, WORLD_MAX,
        {"target": [7.85, 7.75, 2.1], "yaw_deg": 45, "pitch_deg": 30, "zoom": 16.0,
         "char_aspect": 2},
        AMBIENT, frame=(240, 96))
    moon(s)
    slab(s, "ground", "grass-ground", (7.5, 8), (20, 20))
    edged_path(s, "square", (6.6, 6.2), (3.0, 2.2))
    patches(s, "patch-", [(1.6, 4.0, 0.8, 0.5), (12.0, 2.0, 0.7, 0.4), (3.2, 10.6, 0.5, 0.6),
                          (14.0, 8.0, 0.5, 0.7)])
    patches(s, "flag-", [(4.6, 3.6, 0.2, 0.18), (7.2, 3.9, 0.22, 0.2), (2.8, 7.0, 0.2, 0.16)],
            surface="stone-plinth")
    # house-a faces the camera side-on; house-b is turned 45° so its
    # gable end (side window, round gable window) faces the camera: a
    # narrow A-shape that reads apart from house-a's long roof, and both
    # fit across the frame at zoom 15 with a gap between them.
    house(s, "house-a", (6.25, 10.85))
    house(s, "house-b", (12.9, 6.1), yaw=45, windows=("win-side",))
    place(s, "terrace", "terrace", (1.6, 8.2), (3.2, 2.2, 1.65))
    lamp(s, "lamp-square", (6.2, 7.2), intensity=2.0)
    lamp(s, "lamp-gate", (6.0, 3.2), intensity=1.5, radius=5.0)
    place(s, "tree", "broadleaf-tree", (11.4, 11.6), (0.4, 0.4, 2.2))
    for i, (x, y) in enumerate(((0.8, 12.2), (2.2, 13.0), (17.2, 9.0))):
        place(s, f"pine-{i}", "conifer", (x, y), (0.3, 0.3, 1.0))
    place(s, "bush-0", "bush", (3.0, 8.4), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-1", "bush", (2.6, 5.2), (1.0, 0.8, 0.7), kind="decor")
    place(s, "crates", "crate-stack", (8.2, 2.6), (0.9, 0.9, 1.7))
    for i, x in enumerate((2.4, 4.4)):
        place(s, f"fence-{i}", "fence", (x, 3.3), (2.0, 0.12, 0.9))
    grass(s, "grass-", [(3.0, 6.6), (10.0, 2.0), (6.4, 3.4), (0.4, 6.0), (9.6, 10.4),
                         (10.2, 3.6), (5.2, 9.2), (12.6, 10.2)])
    # Rim/fill lights along the wanderer's loop and at the lamplighter.
    for i, pos in enumerate([(5.0, 3.7, 1.7), (7.8, 3.8, 1.7), (8.0, 7.2, 1.7), (3.6, 7.4, 1.7),
                             (4.0, 5.3, 1.7)]):
        fill(s, f"fill-{i}", pos)
    walker(s, [(3.6, 4.4), (8.0, 4.4), (8.0, 7.8), (4.2, 7.8)], speed=1.1)
    place(s, "lamplighter", "lamplighter", (4.9, 6.1), WALKER,
          motion={"type": "controlled", "speed": 1.4})
    return s


def write(name, scene):
    path = os.path.join(OUT, name)
    with open(path, "w") as f:
        json.dump(scene, f, indent=1)
        f.write("\n")
    print("wrote", os.path.relpath(path))


if __name__ == "__main__":
    lane = lantern_lane()
    off, blocked = lamp_variants(lane)
    write("lantern-lane.json", lane)
    write("lantern-lane-lamp-off.json", off)
    write("lantern-lane-lamp-blocked.json", blocked)
    write("hill-corner.json", hill_corner())
