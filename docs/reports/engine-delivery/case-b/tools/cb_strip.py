#!/usr/bin/env python3
"""1:1 strip of one cell rectangle from several `.ocf` frames, side by side
(no scaling), with a 6 px gap. Same glyph masks as ocf_raster.py.

    python3 cb_strip.py MASKS.json COL ROW COLS ROWS OUT.png F1.ocf F2.ocf ...
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ocf_raster import load_masks, tile, write_png  # noqa: E402

mk = load_masks(sys.argv[1])
c0, r0, nc, nr = (int(v) for v in sys.argv[2:6])
out, frames = sys.argv[6], sys.argv[7:]
cw, ch, _ = mk
gap = 6
W = len(frames) * nc * cw + (len(frames) - 1) * gap
H = nr * ch
img = bytearray(W * H * 3)
for k, path in enumerate(frames):
    b = open(path, "rb").read()
    w, h = struct.unpack_from("<HH", b, 4)
    x0 = k * (nc * cw + gap)
    for r in range(nr):
        for c in range(nc):
            n = ((r0 + r) * w + c0 + c) * 7 + 8
            t = tile(mk, tuple(b[n:n + 7]))
            for y in range(ch):
                p = ((r * ch + y) * W + x0 + c * cw) * 3
                img[p:p + cw * 3] = t[y]
write_png(out, W, H, bytes(img))
print("wrote", out, W, "x", H)
