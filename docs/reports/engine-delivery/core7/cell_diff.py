"""Cell-level difference of two many_lights.py runs: per file, frames and
cells that differ in any field, and the largest fg/bg channel change.
Usage: python3 cell_diff.py <A dir> <B dir>"""
import ctypes
import sys
from pathlib import Path

sys.path.insert(0, "bindings/python")
from omni_ascii import _native as n  # noqa: E402

C = n.OmniCell
S = ctypes.sizeof(C)
N = 240 * 96
A, B = Path(sys.argv[1]), Path(sys.argv[2])
for pa in sorted(A.glob("*.bin")):
    a, b = pa.read_bytes(), (B / pa.name).read_bytes()
    frames = cells = glyphs = fg = bg = 0
    for k in range(len(a) // (S * N)):
        fa = (C * N).from_buffer_copy(a[k * S * N:(k + 1) * S * N])
        fb = (C * N).from_buffer_copy(b[k * S * N:(k + 1) * S * N])
        d = 0
        for i in range(N):
            x, y = fa[i], fb[i]
            if bytes(x) != bytes(y):
                d += 1
                glyphs += x.glyph != y.glyph
                fg = max(fg, max(abs(x.fg[c] - y.fg[c]) for c in range(3)))
                bg = max(bg, max(abs(x.bg[c] - y.bg[c]) for c in range(3)))
        cells += d
        frames += d > 0
    print(f"{pa.name}: frames differing {frames}, cells differing {cells}, "
          f"glyph changes {glyphs}, max fg channel diff {fg}, max bg channel diff {bg}")
