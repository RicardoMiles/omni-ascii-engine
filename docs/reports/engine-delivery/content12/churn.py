#!/usr/bin/env python3
"""Wanderer glyph churn in lantern-lane, the content11 measure.

    churn.py SCENE.json FIRST LAST [CLI]

Renders steps FIRST..LAST with `omni-cli render --format json` (default
grid and camera) and prints, per step, the share of cells that show the
wanderer in both frames and change glyph; then the mean.
"""
import json
import os
import subprocess
import sys
import tempfile

scene, first, last = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
cli = sys.argv[4] if len(sys.argv) > 4 else "./target/release/omni-cli"
ids = [e.get("id") for e in json.load(open(scene))["entities"]]
o = ids.index("wanderer")
frames = []
with tempfile.TemporaryDirectory() as tmp:
    for n in range(first, last + 1):
        out = os.path.join(tmp, f"{n}.json")
        subprocess.run([cli, "render", scene, "--steps", str(n), "--format", "json", "--out", out],
                       check=True)
        frames.append([(c["glyph"], c["object"]) for c in json.load(open(out))["frame"]["cells"]])
shares = []
for a, b in zip(frames, frames[1:]):
    both = [i for i in range(len(a)) if a[i][1] == o and b[i][1] == o]
    shares.append(sum(a[i][0] != b[i][0] for i in both) / len(both))
print(f"wanderer churn steps {first}-{last}: " + " ".join(f"{s:.1%}" for s in shares)
      + f" mean {sum(shares) / len(shares):.1%}")
