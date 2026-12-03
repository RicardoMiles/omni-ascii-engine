"""Full-frame comparison for F6 parity.

Canonical form: frame width, height and the raw `OmniCell` records
(16 bytes each, little-endian: glyph, fg rgb, bg rgb, reserved 0, object
u32 with 0xFFFFFFFF = none, depth f32 with +inf = empty). Two frames are
equal only when size and every byte of every cell match, so glyph, colour,
object id and depth (exact f32 bits) are all compared, not just text.

Accepted inputs:
- ``*.cells`` raw records with a sibling ``*.size`` file holding ``W H``;
- ``omni-cells v1`` text dumps (bindings/cpp scene_example, ffi_parity.rs):
  header ``omni-cells v1 W H`` then one line per cell
  ``glyph fgrrggbb bgrrggbb object depth-bits-hex``;
- any of the above text forms gzipped (``*.gz``);
- ``omni-cli render --format json`` output (Rust `CharacterFrame` serde;
  `depth: null` means +inf, `object: null` means none).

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


_V1_HEADER = b"omni-cells v1 "


def to_cells_v1(frame: CanonicalFrame) -> bytes:
    """The ``omni-cells v1`` text dump, byte-identical to the C++/Rust writers."""
    lines = [f"omni-cells v1 {frame.width} {frame.height}\n"]
    for i in range(0, len(frame.cells), _CELL.size):
        rec = frame.cells[i : i + _CELL.size]
        glyph, fg, bg, _, obj, _ = _CELL.unpack(rec)
        bits = int.from_bytes(rec[12:16], "little")
        lines.append(f"{glyph} {fg.hex()} {bg.hex()} {obj} {bits:08x}\n")
    return "".join(lines).encode("ascii")


def from_cells_v1(data: bytes) -> CanonicalFrame:
    head, _, body = data.partition(b"\n")
    w, h = (int(v) for v in head[len(_V1_HEADER) :].split())
    out = bytearray()
    for line in body.splitlines():
        glyph, fg, bg, obj, bits = line.split()
        out += struct.pack(
            "<B3s3sBII", int(glyph), bytes.fromhex(fg.decode()), bytes.fromhex(bg.decode()), 0, int(obj), int(bits, 16)
        )
    return CanonicalFrame(w, h, bytes(out))


def load(path: str | Path) -> CanonicalFrame:
    """Load any accepted form; a ``.gz`` suffix is decompressed first."""
    p = Path(path)
    if p.suffix == ".gz":
        data = gzip.decompress(p.read_bytes())
        inner = Path(p.stem)
        if inner.suffix == ".cells":
            return from_cells_v1(data)
        return from_cli_json(json.loads(data))
    if p.suffix == ".cells" and p.read_bytes()[: len(_V1_HEADER)] == _V1_HEADER:
        return from_cells_v1(p.read_bytes())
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
