#!/usr/bin/env python3
"""Generates assets/scenes/case-b-static.json: the static Case B draft.

Run from the repository root:  python3 assets/scenes/gen/case_b.py

The leader (`rover`) and the companion (`pod`) from
assets/models/vehicles.json, each at three fixed headings, on dark green
ground with two dirt tracks, a few original props and fireflies. Uses
the same schema v2, helpers and shared libraries as scenes.py; nothing in
the engine knows this scene. Headlamps are fixed point lights in front
of each parked vehicle for now: moving, attached lights and the follow
controller wait for the integrator's contract.

Headings (camera at yaw 45 looks from -X,-Y toward +X,+Y; a vehicle
faces +X at yaw 0):
- front:   yaw 225, the front faces the camera;
- oblique: yaw 180, front and right side;
- side:    yaw 315, the right side faces the camera, front to the right.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..",
                                "models", "gen"))
from scenes import USES, grass, place, scene_base, slab, write  # noqa: E402
from vehicles import POD, ROVER  # noqa: E402

HEADINGS = {"front": 225, "oblique": 180, "side": 315}


def turned(x, y, yaw):
    c, s = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))
    return x * c - y * s, x * s + y * c


def footprint(size, yaw):
    """Axis-aligned box round a (length, width) footprint turned by yaw."""
    ca, sa = abs(math.cos(math.radians(yaw))), abs(math.sin(math.radians(yaw)))
    return (round(size[0] * ca + size[1] * sa, 3), round(size[0] * sa + size[1] * ca, 3),
            size[2])


def vehicle(scene, id, asset, size, centre, yaw):
    """A parked vehicle plus one warm headlamp light ahead of its nose,
    low over the ground, so its beam area shows on the grass."""
    place(scene, id, asset, centre, footprint(size, yaw), yaw=yaw)
    dx, dy = turned(size[0] / 2 + 1.2, 0.0, yaw)
    scene["lights"].append({"id": f"{id}-lamps",
                            "pos": [round(centre[0] + dx, 3), round(centre[1] + dy, 3), 0.35],
                            "color": "#ffd070", "intensity": 6.0, "radius": 3.2})


def track(scene, id, centre, length, width, yaw, surface="gravel"):
    """Gravel track strip turned by yaw (scene-local one-part asset)."""
    depth = 0.06
    scene["assets"].append({"id": id, "parts": [
        {"shape": {"type": "box", "half": [length / 2, width / 2, depth / 2]},
         "surface": surface, "offset": [0, 0, depth / 2]}]})
    fx, fy, _ = footprint((length, width, 0), yaw)
    scene["entities"].append({
        "id": id, "material": "none",
        "min": [round(centre[0] - fx / 2, 3), round(centre[1] - fy / 2, 3), 0.015 - depth],
        "max": [round(centre[0] + fx / 2, 3), round(centre[1] + fy / 2, 3), 0.015],
        "kind": "decor", "visual": {"asset": id, "yaw_deg": yaw}})


def case_b_static():
    s = scene_base(
        "case-b-static", 1204, (-14, -14, -1), (30, 30, 10),
        {"target": [6.0, 6.0, 0.9], "yaw_deg": 45, "pitch_deg": 35.264, "zoom": 14.0,
         "char_aspect": 2},
        {"color": "#56705e", "intensity": 0.26}, frame=(240, 96))
    s["uses"] = USES + ["../models/vehicles.json"]
    s["lights"].append({"id": "moon", "pos": [-14.0, -6.0, 26.0], "color": "#b4c0e0",
                        "intensity": 1.1, "radius": 70.0})
    slab(s, "ground", "grass-ground", (7, 7), (21, 21))
    # Two tracks along the screen's width (direction (1, -1)), one per row.
    track(s, "track-back", (8.5, 8.5), 17.0, 2.6, -45)
    track(s, "track-front", (3.5, 3.5), 17.0, 2.4, -45)
    # Cross lanes along (1, 1) through the front and oblique columns, so
    # the headlamp light of those headings falls on gravel too.
    track(s, "lane-0", (1.6, 9.6), 13.0, 2.2, 45)
    track(s, "lane-1", (5.6, 5.6), 13.0, 2.2, 45)
    # Back row: the leader at its three headings. Front row: the companion.
    for name, (x, y) in zip(("front", "oblique", "side"), ((4.5, 12.5), (8.5, 8.5), (12.5, 4.5))):
        vehicle(s, f"rover-{name}", "rover", ROVER, (x, y), HEADINGS[name])
    for name, (x, y) in zip(("front", "oblique", "side"), ((-0.5, 7.5), (3.5, 3.5), (7.5, -0.5))):
        vehicle(s, f"pod-{name}", "pod", POD, (x, y), HEADINGS[name])
    # Props. Behind: a line of conifers and a broadleaf tree.
    for i, (x, y) in enumerate([(6.0, 15.5), (10.5, 13.5), (14.5, 9.5), (2.0, 15.0),
                                (16.0, 5.5)]):
        place(s, f"pine-{i}", "conifer", (x, y), (0.4, 0.4, 3.2))
    place(s, "tree", "broadleaf-tree", (12.6, 11.8), (0.4, 0.4, 2.2))
    # Occluder: crates and a barrel between the camera and the back track's
    # middle, where the leader will later drive behind them.
    place(s, "crates", "crate-stack", (10.6, 4.9), (0.9, 0.9, 1.7))
    place(s, "barrel", "barrel", (11.5, 4.1), (0.8, 0.8, 0.85))
    place(s, "fence-0", "fence", (-1.2, 3.6), (2.0, 0.12, 0.9))
    for i, (x, y) in enumerate([(-1.0, 11.0), (2.2, 2.0), (10.6, -2.0)]):
        place(s, f"bush-{i}", "bush", (x, y), (1.0, 0.8, 0.7), kind="decor")
    grass(s, "grass-", [(1.0, 5.5), (6.5, 2.0), (10.0, 6.0), (6.0, 10.6), (3.5, 9.8),
                         (13.8, 6.8), (-0.4, 1.0), (9.6, 11.4)])
    # Fireflies: small glowing points over the grass at varied heights.
    for i, (x, y, z) in enumerate([(2.0, 6.5, 1.1), (5.5, 1.2, 0.7), (9.2, 3.4, 1.5),
                                   (11.0, 9.6, 1.2), (7.0, 12.6, 1.8), (-0.5, 6.0, 0.9),
                                   (14.6, 2.6, 1.3), (3.2, 13.6, 1.4), (10.2, 0.0, 0.6),
                                   (15.0, 8.0, 0.8)]):
        place(s, f"firefly-{i}", "firefly", (x, y), (0.12, 0.12, 0.12), z0=z, kind="decor")
    return s


if __name__ == "__main__":
    write("case-b-static.json", case_b_static())
