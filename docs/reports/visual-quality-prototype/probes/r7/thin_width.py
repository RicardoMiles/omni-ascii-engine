#!/usr/bin/env python3
"""Drawn width of one object's rows under slow zoom (R6-1).

Renders `omni-cli render --format json` at zoom Z0 * STEP^k, k = 0..N-1,
around TARGET, tick 120, and for every grid row records how many cells show
OBJECT. Between neighbouring steps it reports the largest per-row width
change (rows present in both frames), and how many rows lost the object
entirely ("vanished"). Writes OUT/k<k>.txt crops of the object.

usage: thin_width.py <omni-cli> <scene> <object> <tx,ty,tz> <z0> <step> <n> <grid WxH> <out>
"""
import json
import os
import subprocess
import sys
import tempfile

cli, scene, obj, target, z0, step, n, grid, out = sys.argv[1:10]
obj, z0, step, n = int(obj), float(z0), float(step), int(n)
os.makedirs(out, exist_ok=True)
frames = []
for k in range(n):
    z = z0 * step ** k
    with tempfile.TemporaryDirectory() as d:
        p = os.path.join(d, "f.json")
        subprocess.run([cli, "render", scene, "--steps", "120", "--format", "json", "--zoom", f"{z:.6f}",
                        "--target", target, "--grid", grid, "--out", p], check=True)
        f = json.load(open(p))["frame"]
    w = f["size"]["width"]
    cells = f["cells"]
    rows = {}
    for i, c in enumerate(cells):
        if c["object"] == obj:
            rows.setdefault(i // w, []).append(i % w)
    frames.append(rows)
    with open(os.path.join(out, f"k{k:02d}.txt"), "w") as t:
        t.write(f"zoom {z:.4f}; object {obj} cells per row: "
                + " ".join(f"{r}:{len(v)}" for r, v in sorted(rows.items())) + "\n")
        if rows:
            c0 = min(min(v) for v in rows.values()) - 2
            c1 = max(max(v) for v in rows.values()) + 3
            for r in range(min(rows), max(rows) + 1):
                line = ""
                for col in range(max(0, c0), min(w, c1)):
                    cell = cells[r * w + col]
                    g = chr(cell["glyph"]) if isinstance(cell["glyph"], int) else cell["glyph"]
                    line += g if cell["object"] == obj else ("." if cell["object"] is not None else " ")
                t.write(line + "\n")

H = int(grid.split("x")[1])
worst, vanished, jumps, compared = 0, 0, 0, 0
for a, b in zip(frames, frames[1:]):
    # Row r maps to the row the zoom carries it to (zoom is about the grid
    # centre); compare only rows that are a straight run of the object in
    # both frames and land on a row of the same kind (skip ends of parts).
    for r, cols in a.items():
        rb = round((r + 0.5 - H / 2) * step + H / 2 - 0.5)
        if rb not in b or r - 1 not in a or r + 1 not in a:
            continue
        # Skip rows where the part above/below differs in width (a part
        # boundary: the next row is a different part).
        if len(a[r - 1]) != len(cols) or len(a[r + 1]) != len(cols):
            continue
        d = abs(len(cols) - len(b[rb]))
        compared += 1
        worst = max(worst, d)
        jumps += d >= 2
vanished = sum(1 for f in frames if not f)
print(f"object {obj}, {n} steps x{step} from zoom {z0}: {compared} straight-run row pairs, largest width change {worst} cells, "
      f"row steps changing >= 2 cells: {jumps}, frames without the object: {vanished}")
