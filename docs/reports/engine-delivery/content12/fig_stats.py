#!/usr/bin/env python3
"""Figure numbers from omni-cli CharacterFrame JSON.

    fig_stats.py SCENE.json FRAME.json [FRAME.json ...]

Per frame: median fg luma of the whole frame; then for each walker
(`wanderer`, `lamplighter`): figure cells, largest same-glyph horizontal
run, largest 4-connected same-glyph patch, most common glyph share,
figure vs 3-cell ring median fg luma (the R13 review's formula).
`object` in the frame is the entity index in the scene file.
"""
import collections
import json
import statistics as st
import sys


def luma(x):
    return 0.2126 * x["r"] + 0.7152 * x["g"] + 0.0722 * x["b"]


def main():
    ids = [e.get("id") for e in json.load(open(sys.argv[1]))["entities"]]
    for path in sys.argv[2:]:
        f = json.load(open(path))["frame"]
        c, W, H = f["cells"], f["size"]["width"], f["size"]["height"]
        print(f"== {path} {W}x{H} median fg luma {st.median(luma(x['fg']) for x in c):.1f}")
        for nm in ("wanderer", "lamplighter"):
            if nm not in ids:
                continue
            o = ids.index(nm)
            fig = [i for i, x in enumerate(c) if x["object"] == o]
            if not fig:
                print(f"  {nm}: not in frame")
                continue
            s = set(fig)
            # longest horizontal run of one glyph inside the figure
            run = (0, "")
            for r in range(H):
                n, g = 0, None
                for q in range(W):
                    i = r * W + q
                    if i in s and c[i]["glyph"] != 32:
                        n = n + 1 if c[i]["glyph"] == g else 1
                        g = c[i]["glyph"]
                        if n > run[0]:
                            run = (n, chr(g))
                    else:
                        n, g = 0, None
            # largest 4-connected same-glyph patch inside the figure
            seen, patch = set(), (0, "")
            for i in fig:
                if i in seen or c[i]["glyph"] == 32:
                    continue
                g, stack, k = c[i]["glyph"], [i], 0
                seen.add(i)
                while stack:
                    j = stack.pop()
                    k += 1
                    for d in (1, -1, W, -W):
                        n = j + d
                        if d in (1, -1) and n // W != j // W:
                            continue
                        if n in s and n not in seen and c[n]["glyph"] == g:
                            seen.add(n)
                            stack.append(n)
                if k > patch[0]:
                    patch = (k, chr(g))
            glyphs = collections.Counter(chr(c[i]["glyph"]) for i in fig if c[i]["glyph"] != 32)
            top, tn = glyphs.most_common(1)[0]
            ring = set()
            for i in fig:
                r, q = divmod(i, W)
                for dr in range(-3, 4):
                    for dq in range(-3, 4):
                        if 0 <= r + dr < H and 0 <= q + dq < W:
                            j = (r + dr) * W + q + dq
                            if j not in s:
                                ring.add(j)
            fl = st.median(luma(c[i]["fg"]) for i in fig)
            rl = st.median(luma(c[i]["fg"]) for i in ring) if ring else float("nan")
            print(f"  {nm}: cells {len(fig)}, glyphs {len(glyphs)}, top {top!r} {tn / len(fig):.0%}, "
                  f"run {run[0]} {run[1]!r}, patch {patch[0]} {patch[1]!r}, "
                  f"figure/ring luma {fl:.0f}/{rl:.0f}")


main()
