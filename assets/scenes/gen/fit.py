#!/usr/bin/env python3
"""Framing helper for scene authors (Python standard library only).

    python3 assets/scenes/gen/fit.py assets/scenes/lantern-lane.json [entity ...]

Prints where each entity's visual bounds land on the scene's default
camera grid (same maths as omni-core `Camera::project`: orthographic,
yaw/pitch basis, `char_aspect` rows) and flags entities cut by the frame
edge. With entity names it also prints the camera target and zoom that
frame exactly those entities with a 6 % margin, for close-up views.
Bounds are the rest-pose part boxes (walk swings are ignored).
"""

import json
import math
import os
import sys


def euler_xyz(x, y, z):
    sx, cx = math.sin(x / 2), math.cos(x / 2)
    sy, cy = math.sin(y / 2), math.cos(y / 2)
    sz, cz = math.sin(z / 2), math.cos(z / 2)
    w1, x1, y1, z1 = cx * cy, sx * cy, cx * sy, sx * sy
    return (w1 * cz - z1 * sz, x1 * cz + y1 * sz, y1 * cz - x1 * sz, z1 * cz + w1 * sz)


def rotate(q, v):
    w, x, y, z = q
    # v' = q v q*
    tx = 2 * (y * v[2] - z * v[1])
    ty = 2 * (z * v[0] - x * v[2])
    tz = 2 * (x * v[1] - y * v[0])
    return (v[0] + w * tx + (y * tz - z * ty),
            v[1] + w * ty + (z * tx - x * tz),
            v[2] + w * tz + (x * ty - y * tx))


def half(shape):
    t = shape["type"]
    if t in ("box", "wedge"):
        return shape["half"]
    if t == "ellipsoid":
        return shape["radii"]
    return [shape["radius"], shape["radius"], shape["half_height"]]


def corners(h):
    return [(sx * h[0], sy * h[1], sz * h[2]) for sx in (-1, 1) for sy in (-1, 1) for sz in (-1, 1)]


def asset_points(asset):
    pts = []
    for p in asset["parts"]:
        if p.get("role") == "carve":
            continue
        q = euler_xyz(*[math.radians(a) for a in p.get("rotation_deg", [0, 0, 0])])
        o = p.get("offset", [0, 0, 0])
        for c in corners(half(p["shape"])):
            r = rotate(q, c)
            pts.append((o[0] + r[0], o[1] + r[1], o[2] + r[2]))
    return pts


def load(scene_path):
    scene = json.load(open(scene_path))
    assets = {a["id"]: a for a in scene.get("assets", [])}
    base = os.path.dirname(scene_path)
    for u in scene.get("uses", []):
        lib = json.load(open(os.path.join(base, u)))
        for a in lib.get("assets", []):
            assets[a["id"]] = a
    return scene, assets


def world_points(e, assets):
    mn, mx = e["min"], e["max"]
    v = e.get("visual")
    if not v:
        return corners([(mx[i] - mn[i]) / 2 for i in range(3)]), [(mn[i] + mx[i]) / 2 for i in range(3)]
    anchor = [(mn[0] + mx[0]) / 2 + v.get("offset", [0, 0, 0])[0],
              (mn[1] + mx[1]) / 2 + v.get("offset", [0, 0, 0])[1],
              mn[2] + v.get("offset", [0, 0, 0])[2]]
    q = euler_xyz(0, 0, math.radians(v.get("yaw_deg", 0)))
    return [rotate(q, p) for p in asset_points(assets[v["asset"]])], anchor


def basis(yaw, pitch):
    cy, sy, cp, sp = math.cos(yaw), math.sin(yaw), math.cos(pitch), math.sin(pitch)
    f = (cp * cy, cp * sy, -sp)
    r = (f[1], -f[0], 0.0)
    n = math.hypot(r[0], r[1])
    r = (r[0] / n, r[1] / n, 0.0)
    u = (r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0])
    return r, u


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def main():
    path = sys.argv[1]
    names = sys.argv[2:]
    scene, assets = load(path)
    cam = scene["camera"]
    r, u = basis(math.radians(cam["yaw_deg"]), math.radians(cam["pitch_deg"]))
    W, H = scene["frame"]["width"], scene["frame"]["height"]
    zoom, asp, t = cam["zoom"], cam["char_aspect"], cam["target"]
    sel = []
    for e in scene["entities"]:
        pts, anchor = world_points(e, assets)
        world = [(anchor[0] + p[0], anchor[1] + p[1], anchor[2] + p[2]) for p in pts]
        sx = [dot((p[0] - t[0], p[1] - t[1], p[2] - t[2]), r) for p in world]
        sy = [dot((p[0] - t[0], p[1] - t[1], p[2] - t[2]), u) for p in world]
        c0, c1 = min(sx) * zoom + W / 2, max(sx) * zoom + W / 2
        r0, r1 = H / 2 - max(sy) * zoom / asp, H / 2 - min(sy) * zoom / asp
        cut = c0 < 0 or r0 < 0 or c1 > W or r1 > H
        if not e["id"].startswith(("ground", "path", "yard")):
            print(f"{e['id']:16s} cols {c0:7.1f}..{c1:7.1f} rows {r0:6.1f}..{r1:6.1f}"
                  + ("  CUT" if cut else ""))
        if e["id"] in names:
            sel.append((sx, sy, world))
    if sel:
        xs = [v for s in sel for v in s[0]]
        ys = [v for s in sel for v in s[1]]
        cx, cy = (min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2
        span_x, span_y = (max(xs) - min(xs)) * 1.06, (max(ys) - min(ys)) * 1.06
        z = min(W / span_x, H * asp / span_y)
        tgt = [t[i] + r[i] * cx + u[i] * cy for i in range(3)]
        print(f"fit {names}: target {[round(v, 2) for v in tgt]} zoom {z:.1f} (grid {W}x{H})")


if __name__ == "__main__":
    main()
