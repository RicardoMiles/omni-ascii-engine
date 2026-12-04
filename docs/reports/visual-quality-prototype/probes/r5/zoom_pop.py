#!/usr/bin/env python3
"""Zoom popping of a thin-part object (lamp post: cage bars, pole).

Renders frames at zoom Z0 * 1.02^k (k = 0..N-1, the demo's per-frame zoom
step) around TARGET with `omni-cli render --format json`, counts the cells
showing OBJECT, and normalises by zoom^2 (a smoothly scaling object keeps
count/zoom^2 nearly constant). Popping = mean |relative step| of that ratio
between neighbouring zoom steps. Also writes the object's text crop of each
frame to OUT/zoom-<k>.txt for viewing.

usage: zoom_pop.py <omni-cli> <scene> <object id> <tx,ty,tz> <z0> <n> <out dir>
"""
import json
import os
import subprocess
import sys
import tempfile

cli, scene, obj, target, z0, n, out = sys.argv[1:8]
obj, z0, n = int(obj), float(z0), int(n)
os.makedirs(out, exist_ok=True)
ratios = []
for k in range(n):
    z = z0 * 1.02 ** k
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "f.json")
        subprocess.run([cli, "render", scene, "--steps", "120", "--format", "json", "--zoom", f"{z:.6f}",
                        "--target", target, "--out", p], check=True)
        f = json.load(open(p))["frame"]
    w, h = f["size"]["width"], f["size"]["height"]
    cells = f["cells"]
    mine = [i for i, c in enumerate(cells) if c["object"] == obj]
    ratios.append(len(mine) / (z * z))
    if mine:
        rs = [i // w for i in mine]
        cs = [i % w for i in mine]
        r0, r1, c0, c1 = min(rs), max(rs), min(cs), max(cs)
        with open(os.path.join(out, f"zoom-{k:02d}.txt"), "w") as t:
            t.write(f"zoom {z:.3f} target {target}; rows {r0}..{r1} cols {c0}..{c1}; '.' = other object, ' ' = empty\n")
            for r in range(r0, r1 + 1):
                line = ""
                for c in range(c0, c1 + 1):
                    cell = cells[r * w + c]
                    g = chr(cell["glyph"]) if isinstance(cell["glyph"], int) else cell["glyph"]
                    line += g if cell["object"] == obj else ("." if cell["object"] is not None else " ")
                t.write(line + "\n")
steps = [abs(b - a) / ((a + b) / 2) for a, b in zip(ratios, ratios[1:])]
print(f"object {obj}: {n} zoom steps x1.02 from {z0}: mean |step| of cells/zoom^2 = {100 * sum(steps) / len(steps):.2f}%, "
      f"max {100 * max(steps):.2f}%")
