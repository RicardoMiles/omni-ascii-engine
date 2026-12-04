"""Full-frame comparison for F6 parity.

Canonical form: frame width, height and the raw `OmniCell` records
(16 bytes each, little-endian: glyph, fg rgb, bg rgb, reserved 0, object
u32 with 0xFFFFFFFF = none, depth f32 with +inf = empty). Two frames are
equal only when size and every byte of every cell match, so glyph, colour,
object id and depth (exact f32 bits) are all compared, not just text.

Accepted inputs:
- ``*.cells`` raw records with a sibling ``*.size`` file holding ``W H``;
- ``omni-cli render --format json`` output, optionally gzipped (``.gz``)
  (Rust `CharacterFrame` serde; `depth: null` means +inf, `object: null`
  means none).

    python -m omni_ascii.compare A B   # exit 0 identical, 1 different
"""

from __future__ import annotations

import gzip
import json
import math
import struct
import sys
from dataclasses import dataclass
from pathlib import Path

_CELL = struct.Struct("<B3s3sBIf")
NO_OBJECT = 0xFFFF_FFFF


@dataclass(frozen=True)
class CanonicalFrame:
    width: int
    height: int
    cells: bytes  # width*height*16 bytes

    def __post_init__(self) -> None:
        if len(self.cells) != self.width * self.height * _CELL.size:
            raise ValueError(
                f"{len(self.cells)} cell bytes for a {self.width}x{self.height} frame"
            )


def _rgb(c: dict[str, int]) -> bytes:
    return bytes((c["r"], c["g"], c["b"]))


def from_cli_json(doc: dict) -> CanonicalFrame:
    """Canonical frame from `omni-cli render --format json` (or a bare frame)."""
    frame = doc.get("frame", doc)
    size = frame["size"]
    out = bytearray()
    for c in frame["cells"]:
        depth = math.inf if c["depth"] is None else float(c["depth"])
        obj = NO_OBJECT if c["object"] is None else int(c["object"])
        out += _CELL.pack(c["glyph"], _rgb(c["fg"]), _rgb(c["bg"]), 0, obj, depth)
    return CanonicalFrame(size["width"], size["height"], bytes(out))


def load(path: str | Path) -> CanonicalFrame:
    """Load any accepted form; a ``.gz`` suffix is decompressed first."""
    p = Path(path)
    if p.suffix == ".gz":
        return from_cli_json(json.loads(gzip.decompress(p.read_bytes())))
    if p.suffix == ".cells":
        w, h = (int(v) for v in p.with_suffix(".size").read_text().split())
        return CanonicalFrame(w, h, p.read_bytes())
    return from_cli_json(json.loads(p.read_text()))


def write(frame: CanonicalFrame, cells_path: str | Path) -> None:
    """Write `X.cells` and `X.size`."""
    p = Path(cells_path)
    p.write_bytes(frame.cells)
    p.with_suffix(".size").write_text(f"{frame.width} {frame.height}\n")


def diff(a: CanonicalFrame, b: CanonicalFrame) -> list[str]:
    """Human-readable differences (empty when identical); at most 10 cells."""
    if (a.width, a.height) != (b.width, b.height):
        return [f"size {a.width}x{a.height} != {b.width}x{b.height}"]
    out = []
    names = ("glyph", "fg", "bg", "reserved", "object", "depth")
    for i, (ca, cb) in enumerate(zip(_CELL.iter_unpack(a.cells), _CELL.iter_unpack(b.cells))):
        if ca != cb or a.cells[i * 16 : i * 16 + 16] != b.cells[i * 16 : i * 16 + 16]:
            fields = [f"{k} {x!r}!={y!r}" for k, x, y in zip(names, ca, cb) if x != y]
            out.append(f"cell ({i % a.width},{i // a.width}): " + (", ".join(fields) or "bits"))
            if len(out) == 10:
                out.append("...")
                break
    return out


def summary(f: CanonicalFrame) -> dict[str, int]:
    """Counts that show a frame is not trivially empty."""
    cells = list(_CELL.iter_unpack(f.cells))
    return {
        "cells": len(cells),
        "glyph_non_space": sum(c[0] != 0x20 for c in cells),
        "with_object": sum(c[4] != NO_OBJECT for c in cells),
        "finite_depth": sum(math.isfinite(c[5]) for c in cells),
        "distinct_fg": len({c[1] for c in cells}),
        "distinct_bg": len({c[2] for c in cells}),
        "distinct_objects": len({c[4] for c in cells} - {NO_OBJECT}),
    }


def main(argv: list[str]) -> int:
    if len(argv) != 2:
        print("usage: python -m omni_ascii.compare A B", file=sys.stderr)
        return 2
    a, b = load(argv[0]), load(argv[1])
    d = diff(a, b)
    if d:
        print(f"DIFFERENT {argv[0]} {argv[1]}")
        print("\n".join(d))
        return 1
    print(f"IDENTICAL {a.width}x{a.height} {len(a.cells)} bytes {summary(a)}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
