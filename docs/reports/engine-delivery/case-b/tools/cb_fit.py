#!/usr/bin/env python3
"""Fits the fixed Case B camera to the whole drive (R14-2).

    python3 cb_fit.py TARGETS COLS ROWS [MARGIN_CELLS]

Reads the pose-target script, takes every step's leader and companion box
corners (assets/models/gen/vehicles.py ROVER / POD sizes) and a ground area
ahead of each car where its headlamp pool falls (1-7.5 ahead, 2.6 to each
side), projects them with the camera formula of omni-core camera.rs
(orthographic, yaw 45, pitch 35.264, char aspect 2) and prints the largest
zoom (columns per world unit) that keeps all of it MARGIN cells inside a
COLS x ROWS frame, with the camera target that centres it (z = 1.0).
This only chooses scene numbers; the rendered frames are the check.
"""
import math
import sys

YAW, PITCH, ASPECT = math.radians(45), math.radians(35.264), 2.0
SIZES = {0: (4.4, 2.0, 2.05), 1: (3.3, 1.8, 2.15)}  # leader, companion (L, W, H)

sy_, cy_ = math.sin(YAW), math.cos(YAW)
sp, cp = math.sin(PITCH), math.cos(PITCH)
fwd = (cp * cy_, cp * sy_, -sp)
r = (fwd[1], -fwd[0], 0.0)
n = math.hypot(*r)
right = (r[0] / n, r[1] / n, 0.0)
up = (right[1] * fwd[2] - right[2] * fwd[1], right[2] * fwd[0] - right[0] * fwd[2],
      right[0] * fwd[1] - right[1] * fwd[0])


def dot(a, b):
    return sum(x * y for x, y in zip(a, b))


rows = [l.split() for l in open(sys.argv[1]) if l[0].isdigit()]
cols_n, rows_n = int(sys.argv[2]), int(sys.argv[3])
margin = float(sys.argv[4]) if len(sys.argv) > 4 else 3.0
objs = sorted({int(r[1]) for r in rows})
pts = []
for row in rows:
    o = objs.index(int(row[1]))
    x, y, yaw = float(row[2]), float(row[3]), float(row[5])
    L, W, H = SIZES[o]
    c, s = math.cos(yaw), math.sin(yaw)
    for lx in (-L / 2, L / 2):
        for ly in (-W / 2, W / 2):
            for z in (0.0, H):
                pts.append((x + lx * c - ly * s, y + lx * s + ly * c, z))
    for lx in (L / 2 + 1.0, L / 2 + 7.5):
        for ly in (-2.6, 2.6):
            pts.append((x + lx * c - ly * s, y + lx * s + ly * c, 0.0))
sx = [dot(p, right) for p in pts]
su = [dot(p, up) for p in pts]
w, h = max(sx) - min(sx), max(su) - min(su)
zoom = min((cols_n - 2 * margin) / w, (rows_n - 2 * margin) * ASPECT / h)
cx, cu = (max(sx) + min(sx)) / 2, (max(su) + min(su)) / 2
base = [right[i] * cx + up[i] * cu for i in range(3)]
k = (1.0 - base[2]) / fwd[2]
target = [base[i] + fwd[i] * k for i in range(3)]
print(f"extent {w:.2f} x {h:.2f} world units (right x up); zoom <= {zoom:.2f} "
      f"(cols need {w * zoom:.0f}, rows need {h * zoom / ASPECT:.0f})")
print("target", [round(v, 2) for v in target])
