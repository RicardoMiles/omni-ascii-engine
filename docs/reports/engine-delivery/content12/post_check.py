#!/usr/bin/env python3
"""Which frames of the lantern-lane `character` view have a lamp post or
other object inside the walker's bounding box?

    post_check.py SCENE.json FIRST LAST STEP

For each frame renders the follow view (zoom 36, grid 120x60) with
`omni-cli render` and counts non-figure cells of lamp-post entities that
lie in the figure's bounding box (columns and rows of its cells, so a post
running through the figure counts). Prints one line per frame.
"""
import json
import os
import subprocess
import sys
import tempfile

scene, first, last, step = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
ents = [e.get("id") for e in json.load(open(scene))["entities"]]
walker = ents.index("wanderer")
lamps = {i for i, e in enumerate(ents) if e and e.startswith("lamp")}
with tempfile.TemporaryDirectory() as tmp:
    for n in range(first, last + 1, step):
        out = os.path.join(tmp, "f.json")
        subprocess.run(["./target/release/omni-cli", "render", scene, "--steps", str(n),
                        "--format", "json", "--follow", "wanderer", "--zoom", "36",
                        "--grid", "120x60", "--out", out], check=True)
        f = json.load(open(out))["frame"]
        w = f["size"]["width"]
        cells = f["cells"]
        fig = [i for i, c in enumerate(cells) if c["object"] == walker]
        if not fig:
            print(n, "walker not in frame")
            continue
        cols = [i % w for i in fig]
        rows = [i // w for i in fig]
        box = [i for i, c in enumerate(cells)
               if min(cols) <= i % w <= max(cols) and min(rows) <= i // w <= max(rows)]
        post = sum(1 for i in box if cells[i]["object"] in lamps)
        other = sum(1 for i in box if cells[i]["object"] not in lamps and cells[i]["object"] != walker
                    and cells[i]["glyph"] != 32 and cells[i]["object"] is not None)
        print(f"frame {n}: figure cells {len(fig)}, lamp cells in its box {post}, other objects {other}")
