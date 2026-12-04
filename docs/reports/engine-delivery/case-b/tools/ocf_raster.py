#!/usr/bin/env python3
"""Turns CharacterFrame dumps (`.ocf`, written by examples/case_b_follow.rs)
into pixels, using glyph coverage masks taken from omni-desktop's own PNG
output. Python standard library only (zlib); ffmpeg for the video.

    # 1. masks from desktop PNG(s) + the CLI JSON of the same frame(s)
    ocf_raster.py masks OUT.json PNG FRAME.json [PNG FRAME.json ...]
    # 2. one PNG still from an .ocf
    ocf_raster.py png MASKS.json IN.ocf OUT.png
    # 3. raw RGB24 of every .ocf in a dir, in name order, to stdout (pipe to ffmpeg)
    ocf_raster.py raw MASKS.json DIR

Each desktop tile is `bg + cov·(fg − bg)` per channel (glyphs.rs, ADR 0003),
so cov is read back per pixel from cells with high fg/bg contrast and
averaged. The raster is therefore the engine's own cell output (glyph, fg,
bg per cell) drawn with the desktop's glyph shapes; it is not a desktop
capture, and a glyph missing from the sample frames draws as its bg only
(the tool lists missing glyphs).
"""
import json
import os
import struct
import sys
import zlib


def read_png(path):
    data = open(path, "rb").read()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", path
    pos, idat, w = 8, b"", 0
    while pos < len(data):
        n, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + n]
        if kind == b"IHDR":
            w, h, depth, ctype = struct.unpack(">IIBB", body[:10])
            assert depth == 8 and ctype in (2, 6), (depth, ctype)
            bpp = 3 if ctype == 2 else 4
        elif kind == b"IDAT":
            idat += body
        pos += 12 + n
    raw = zlib.decompress(idat)
    stride = w * bpp
    rows, prev = [], bytearray(stride)
    for y in range(h):
        f = raw[y * (stride + 1)]
        line = bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - bpp] if i >= bpp else 0
            b = prev[i]
            c = prev[i - bpp] if i >= bpp else 0
            if f == 1:
                line[i] = (line[i] + a) & 255
            elif f == 2:
                line[i] = (line[i] + b) & 255
            elif f == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif f == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 255
        rows.append(bytes(line))
        prev = line
    return w, h, bpp, rows


def write_png(path, w, h, rgb):
    raw = b"".join(b"\x00" + rgb[y * w * 3:(y + 1) * w * 3] for y in range(h))

    def chunk(k, b):
        return struct.pack(">I", len(b)) + k + b + struct.pack(">I", zlib.crc32(k + b) & 0xffffffff)

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


def masks(out, pairs):
    acc = {}  # glyph -> (sum list, weight list)
    cw = ch = None
    for png, fj in pairs:
        w, h, bpp, rows = read_png(png)
        f = json.load(open(fj))["frame"]
        gw, gh = f["size"]["width"], f["size"]["height"]
        cw, ch = w // gw, h // gh
        for i, c in enumerate(f["cells"]):
            g = c["glyph"]
            if g == 32:
                continue
            fg, bg = (c["fg"]["r"], c["fg"]["g"], c["fg"]["b"]), (c["bg"]["r"], c["bg"]["g"], c["bg"]["b"])
            k = max(range(3), key=lambda j: abs(fg[j] - bg[j]))
            d = fg[k] - bg[k]
            if abs(d) < 60:
                continue
            r, q = divmod(i, gw)
            s, wt = acc.setdefault(g, ([0.0] * (cw * ch), [0.0]))
            for y in range(ch):
                row = rows[r * ch + y]
                for x in range(cw):
                    v = row[(q * cw + x) * bpp + k]
                    s[y * cw + x] += min(1.0, max(0.0, (v - bg[k]) / d)) * abs(d)
            wt[0] += abs(d)
    m = {chr(g): [round(v / wt[0], 3) for v in s] for g, (s, wt) in acc.items()}
    missing = [chr(g) for g in range(33, 127) if chr(g) not in m]
    json.dump({"cell": [cw, ch], "masks": m}, open(out, "w"))
    print(f"masks: {len(m)} glyphs, cell {cw}x{ch}; missing {''.join(missing)!r}", file=sys.stderr)


def load_masks(p):
    d = json.load(open(p))
    return d["cell"][0], d["cell"][1], {ord(k): v for k, v in d["masks"].items()}


TILES = {}


def tile(mk, key):
    """Pixel rows of one cell, cached per (glyph, fg, bg) like the desktop."""
    t = TILES.get(key)
    if t is None:
        cw, ch, m = mk
        g, fr, fg_, fb, br, bg_, bb = key
        cov = m.get(g)
        t = []
        for y in range(ch):
            row = bytearray()
            for x in range(cw):
                a = cov[y * cw + x] if cov else 0.0
                row += bytes((int(br + a * (fr - br) + 0.5), int(bg_ + a * (fg_ - bg_) + 0.5),
                              int(bb + a * (fb - bb) + 0.5)))
            t.append(bytes(row))
        if len(TILES) > 200000:
            TILES.clear()
        TILES[key] = t
    return t


def raster(mk, ocf):
    cw, ch, _ = mk
    b = open(ocf, "rb").read()
    assert b[:4] == b"OCF1", ocf
    gw, gh = struct.unpack("<HH", b[4:8])
    out = []
    for r in range(gh):
        tiles = [tile(mk, tuple(b[8 + 7 * i:15 + 7 * i])) for i in range(r * gw, (r + 1) * gw)]
        for y in range(ch):
            out.append(b"".join(t[y] for t in tiles))
    return gw * cw, gh * ch, b"".join(out)


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "masks":
        a = sys.argv[3:]
        masks(sys.argv[2], list(zip(a[0::2], a[1::2])))
    elif cmd == "png":
        w, h, rgb = raster(load_masks(sys.argv[2]), sys.argv[3])
        write_png(sys.argv[4], w, h, rgb)
    elif cmd == "raw":
        mk = load_masks(sys.argv[2])
        d = sys.argv[3]
        for n in sorted(x for x in os.listdir(d) if x.endswith(".ocf")):
            sys.stdout.buffer.write(raster(mk, os.path.join(d, n))[2])
    else:
        sys.exit(__doc__)
