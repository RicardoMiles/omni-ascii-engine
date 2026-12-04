"""Compare runs of many_lights.py: A (a library under test) against B (the
all-lights reference). Pop = a non-walker cell whose glyph changes between
consecutive A frames while B's does not. Luma jump = A fg luma changes by
> 16 while B's changes by < 4 (R12/R13 review method).

Usage: python3 many_lights_cmp.py <A dir> <B dir> [16]"""
import ctypes
import statistics as st
import sys
from pathlib import Path

sys.path.insert(0, "bindings/python")
from omni_ascii import _native as n  # noqa: E402

C = n.OmniCell
S = ctypes.sizeof(C)
A_DIR, B_DIR = Path(sys.argv[1]), Path(sys.argv[2])
extra = len(sys.argv) > 3 and sys.argv[3] == "16"
WALKER = {"lantern-lane": 60, "hill-corner": 35, "lantern-lane-16": 60}


def load(p, cells):
    b = p.read_bytes()
    return [(C * cells).from_buffer_copy(b[k * S * cells:(k + 1) * S * cells])
            for k in range(len(b) // (S * cells))]


def luma(c):
    f = c.fg
    return 0.2126 * f[0] + 0.7152 * f[1] + 0.0722 * f[2]


scenes = ["lantern-lane-16"] if extra else ["lantern-lane", "hill-corner"]
for name in scenes:
    for ex in ("e1", "e2", "e3"):
        pa, pb = A_DIR / f"{name}-{ex}.bin", B_DIR / f"{name}-{ex}.bin"
        cells = 240 * 96
        if pa.stat().st_size % (S * cells):
            raise SystemExit(f"unexpected frame size in {pa}")
        A, B = load(pa, cells), load(pb, cells)
        walker = WALKER[name]
        same_g = [sum(a[i].glyph != b[i].glyph for i in range(cells)) for a, b in zip(A, B)]
        dl = [st.mean(luma(b[i]) - luma(a[i]) for i in range(cells)) for a, b in zip(A, B)]
        pops, jumps = [], []
        for t in range(1, len(A)):
            a0, a1, b0, b1 = A[t - 1], A[t], B[t - 1], B[t]
            g = j = 0
            for i in range(cells):
                if a1[i].object == walker or a0[i].object == walker:
                    continue
                if a1[i].glyph != a0[i].glyph and b1[i].glyph == b0[i].glyph:
                    g += 1
                if abs(luma(a1[i]) - luma(a0[i])) > 16 and abs(luma(b1[i]) - luma(b0[i])) < 4:
                    j += 1
            pops.append(g)
            jumps.append(j)
        print(f"{name} {ex}: pops max {max(pops)} median {st.median(pops)} "
              f"frames>0 {sum(x > 0 for x in pops)}/{len(pops)}; "
              f"luma jumps max {max(jumps)} frames>0 {sum(x > 0 for x in jumps)}; "
              f"glyphs differing from reference per frame max {max(same_g)}; "
              f"mean fg luma reference-minus-A {min(dl):.2f}..{max(dl):.2f}")
