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
WALKER = (0.5, 0.5, 2.3)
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


def lamp(scene, id, centre, intensity=4.5, radius=8.5, enabled=True):
    place(scene, id, "lamp-post", centre, LAMP)
    scene["lights"].append({"id": id, "pos": [centre[0] + LANTERN_OFFSET[0], centre[1] + LANTERN_OFFSET[1],
                                    LANTERN_OFFSET[2]],
                            "color": "#ffb060", "intensity": intensity, "radius": radius,
                            "enabled": enabled})


def window_light(scene, id, pos, intensity=1.8, radius=3.6):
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


# ------------------------------------------------------------- layout A
def lantern_lane():
    """Night lane: a steep-roofed house with warm arched windows, a terrace,
    trees and two lamp posts; the wanderer walks a loop past the lamps."""
    s = scene_base(
        "lantern-lane", 1203, (-4, -4, -1), (26, 24, 12),
        {"target": [9.8, 6.0, 1.8], "yaw_deg": 45, "pitch_deg": 35.264, "zoom": 20.0,
         "char_aspect": 2},
        {"color": "#5a6ea8", "intensity": 0.62})
    slab(s, "ground", "grass-ground", (11, 10), (14, 13))
    slab(s, "path-door", "path-stone", (8, 6.2), (0.8, 3.6), top=0.02, depth=0.1)
    slab(s, "path-lane", "path-stone", (11.4, 2.4), (6.6, 0.8), top=0.02, depth=0.1)
    slab(s, "yard", "dirt", (15.5, 6.0), (2.4, 1.4), top=0.01, depth=0.1)
    # House front (-Y face) at y = 10; footprint 6 × 4.8.
    place(s, "house", "steep-house", (8, 12.4), (6.0, 4.8, 3.4))
    window_light(s, "win-left", (6.25, 9.45, 1.55))
    window_light(s, "win-right", (9.75, 9.45, 1.55))
    window_light(s, "win-side", (4.45, 12.4, 1.6))
    place(s, "terrace", "terrace", (14.4, 9.6), (3.2, 2.2, 1.65))
    place(s, "crates", "crate-stack", (11.8, 9.0), (0.9, 0.9, 1.7))
    lamp(s, "lamp-door", (9.6, 6.4))
    lamp(s, "lamp-lane", (5.6, 2.2))
    lamp(s, "lamp-terrace", (16.9, 7.4), intensity=3.6, radius=7.0)
    place(s, "tree-west", "broadleaf-tree", (2.2, 14.6), (0.4, 0.4, 2.2))
    place(s, "tree-east", "broadleaf-tree", (19.0, 13.0), (0.4, 0.4, 2.2))
    place(s, "pine-0", "conifer", (0.6, 7.5), (0.3, 0.3, 1.0))
    place(s, "pine-1", "conifer", (20.5, 6.5), (0.3, 0.3, 1.0))
    place(s, "pine-2", "conifer", (14.0, 15.6), (0.3, 0.3, 1.0))
    place(s, "bush-0", "bush", (5.0, 9.3), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-1", "bush", (11.0, 9.4), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-2", "bush", (17.4, 8.8), (1.0, 0.8, 0.7), kind="decor")
    for i, x in enumerate((13.0, 15.0, 17.0, 19.0)):
        place(s, f"fence-{i}", "fence", (x, 0.6), (2.0, 0.12, 0.9))
    grass(s, "grass-", [(3.0, 4.5), (5.8, 7.6), (10.4, 4.8), (12.6, 6.4), (6.2, 0.4),
                         (2.0, 10.2), (17.8, 4.0), (16.4, 11.6), (1.0, 2.0), (9.6, 0.2),
                         (19.2, 9.6), (12.2, 12.8), (4.0, 16.4), (20.4, 2.6)])
    # Loop down the door path, along the lane, and back past the door lamp.
    walker(s, [(7.75, 7.4), (7.75, 2.6), (13.0, 2.6), (13.0, 5.4), (10.4, 5.4),
               (10.4, 7.4)], yaw=-90)
    return s


def lamp_variants(base):
    """Same layout and camera: the door lamp off, and blocked by crates."""
    off = copy.deepcopy(base)
    off["name"] = base["name"] + "-lamp-off"
    for l in off["lights"]:
        if l["id"] == "lamp-door":
            l["enabled"] = False
    blocked = copy.deepcopy(base)
    blocked["name"] = base["name"] + "-lamp-blocked"
    # A crate stack right beside the lamp, between it and the house front.
    place(blocked, "blocker", "crate-stack", (9.3, 7.2), (0.9, 0.9, 1.7))
    return off, blocked


# ------------------------------------------------------------- layout B
def hill_corner():
    """Second layout: two houses at a corner (one turned to face -X), a
    terrace between them, a pine row and one lamp; a different walk loop."""
    s = scene_base(
        "hill-corner", 4401, (-4, -4, -1), (24, 24, 12),
        {"target": [8.0, 7.4, 1.8], "yaw_deg": 45, "pitch_deg": 35.264, "zoom": 18.0,
         "char_aspect": 2},
        {"color": "#566aa4", "intensity": 0.6})
    slab(s, "ground", "grass-ground", (10, 10), (13, 13))
    slab(s, "square", "path-stone", (7.5, 6.5), (3.5, 3.0), top=0.02, depth=0.1)
    # House A faces -Y at the back; house B is turned 90° so its front
    # (asset -Y) faces world +X... yaw -90 turns asset -Y toward world -X.
    place(s, "house-a", "steep-house", (9.5, 14.0), (6.0, 4.8, 3.4))
    window_light(s, "a-win-left", (7.75, 11.05, 1.55))
    window_light(s, "a-win-right", (11.25, 11.05, 1.55))
    place(s, "house-b", "steep-house", (15.6, 6.0), (4.8, 6.0, 3.4), yaw=-90)
    window_light(s, "b-win", (13.65, 4.25, 1.55))
    place(s, "terrace", "terrace", (4.0, 11.2), (3.2, 2.2, 1.65))
    lamp(s, "lamp-square", (5.2, 5.0), intensity=2.8)
    for i, x in enumerate((0.5, 2.0, 3.5)):
        place(s, f"pine-{i}", "conifer", (x, 2.0 + i * 0.4), (0.3, 0.3, 1.0))
    place(s, "tree", "broadleaf-tree", (18.5, 13.5), (0.4, 0.4, 2.2))
    place(s, "bush-0", "bush", (13.0, 11.0), (1.0, 0.8, 0.7), kind="decor")
    place(s, "bush-1", "bush", (1.4, 8.6), (1.0, 0.8, 0.7), kind="decor")
    for i, y in enumerate((9.5, 11.5, 13.5)):
        place(s, f"fence-{i}", "fence", (13.3, y), (0.12, 2.0, 0.9), yaw=90)
    grass(s, "grass-", [(2.0, 5.0), (11.6, 3.0), (6.5, 1.0), (10.8, 9.6), (16.5, 11.0),
                         (1.0, 12.8), (8.0, 10.6), (19.5, 3.0), (15.0, 1.5)])
    walker(s, [(4.0, 4.0), (10.6, 4.0), (10.6, 9.4), (6.6, 9.4), (6.6, 7.8), (4.0, 7.8)],
           speed=1.15)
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
