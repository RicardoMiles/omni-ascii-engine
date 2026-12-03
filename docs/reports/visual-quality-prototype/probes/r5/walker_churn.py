#!/usr/bin/env python3
"""Per-frame texture churn on the walker with a static camera.

For frames FIRST..LAST of a scene (one fixed step per frame), renders each
frame with `omni-cli render --format json` and counts, for every pair of
consecutive frames:
  raw  = cells that show the walker in both frames with a different glyph;
  comp = the same after the best whole-cell shift (dx, dy in -3..3) of the
         previous frame, i.e. with the walker's own motion removed. What is
         left is texture reshuffling ("boil").

usage: walker_churn.py <omni-cli> <scene.json> <walker entity index> [first last [zoom [tx,ty,tz]]]
"""
import json
import os
import subprocess
import sys
import tempfile

cli, scene, walker = sys.argv[1], sys.argv[2], int(sys.argv[3])
first = int(sys.argv[4]) if len(sys.argv) > 4 else 101
last = int(sys.argv[5]) if len(sys.argv) > 5 else 160
view = []
if len(sys.argv) > 6:
    view += ["--zoom", sys.argv[6]]
if len(sys.argv) > 7:
    view += ["--target", sys.argv[7]]


def frame(steps):
    with tempfile.TemporaryDirectory() as d:
        out = os.path.join(d, "f.json")
        subprocess.run([cli, "render", scene, "--steps", str(steps), "--format", "json", "--out", out] + view, check=True)
        f = json.load(open(out))["frame"]
        return f["size"]["width"], f["cells"]


def compensated(w, prev, cur):
    cur_cells = [(i, c) for i, c in enumerate(cur) if c["object"] == walker]
    best = None
    for dy in range(-3, 4):
        for dx in range(-3, 4):
            n = both = 0
            for i, c in cur_cells:
                j = i - dy * w - dx
                if 0 <= j < len(prev) and prev[j]["object"] == walker:
                    both += 1
                    n += prev[j]["glyph"] != c["glyph"]
            if both * 2 >= len(cur_cells) and (best is None or n < best):
                best = n
    return best or 0


w, prev = frame(first)
raw, comp, covered = [], [], []
for s in range(first + 1, last + 1):
    _, cur = frame(s)
    raw.append(sum(1 for a, b in zip(prev, cur)
                   if a["object"] == walker and b["object"] == walker and a["glyph"] != b["glyph"]))
    covered.append(sum(1 for c in cur if c["object"] == walker))
    comp.append(compensated(w, prev, cur))
    prev = cur
n, tot = len(raw), max(1, sum(covered))
print(f"frames {first}..{last} view {view or 'scene default'}: walker cells/frame {sum(covered)/n:.1f}; "
      f"raw glyph changes/frame {sum(raw)/n:.1f} ({100*sum(raw)/tot:.1f}%), max {max(raw)}; "
      f"after best whole-cell shift {sum(comp)/n:.1f} ({100*sum(comp)/tot:.1f}%)")
