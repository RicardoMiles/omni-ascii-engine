#!/usr/bin/env python3
"""Case B motion checks on real CharacterFrames (R14-1 / R14-2), via the C ABI.

    python3 cb_motion.py ROOT LIB SCENE TARGETS [LAMPS_OFF_SCENE]

Replays the pose-target script step by step, renders after every step and
prints, per leader-script phase:
- A-B-A glyph flicker on each car's own cells: a cell whose glyph at step
  s-1 equals the glyph at s+1 but differs at s, with the same car object in
  all three frames (the R14 `r14_cbphase.py` rule);
- each car's cell count.
Then the framing over the whole run: the smallest margin (cells) between
any car cell and the frame edge, and, when LAMPS_OFF_SCENE is given, the
smallest margin of the headlamp pool (cells whose fg differs from the
lamps-off frame at the same poses, cars excluded) sampled every 10 steps.
Object ids are read from the script (leader first, then companion).
"""
import os
import struct
import sys
from pathlib import Path

root = Path(sys.argv[1])
os.environ["OMNI_FFI_LIB"] = os.path.abspath(sys.argv[2])
sys.path.insert(0, str(root / "bindings/python"))
sys.path.insert(0, str(root / "bindings/python/examples"))
from omni_ascii import Engine  # noqa: E402
from replay_targets import read_targets  # noqa: E402

T = read_targets(Path(sys.argv[4]))
OFF = sys.argv[5] if len(sys.argv) > 5 else None
LEAD, COMP = T[0][1], T[1][1]
PH = [(1, 360, "forward"), (361, 450, "turn-left-90"), (451, 690, "forward-2"),
      (691, 735, "turn-right-45"), (736, 915, "stop"), (916, 1155, "restart"),
      (1156, 1200, "end")]
STEPS = max(t[0] for t in T) + 1
# CB_RANGE=a:b renders only steps a-1..b (flicker only, no framing): a quick
# check while tuning. Unset: every step.
RA, RB = (int(v) for v in os.environ.get("CB_RANGE", f"0:{STEPS}").split(":"))
QUICK = "CB_RANGE" in os.environ
CELL = 16  # OmniCell: glyph u32, fg rgb, bg rgb, pad, object u32, depth f32


def phase(s):
    return next(n for a, b, n in PH if a <= s <= b)


def obj(buf, off):
    return struct.unpack_from("<I", buf, off + 8)[0]


def margins(cells, w, h):
    """Smallest distance from any listed cell to the frame edge."""
    if not cells:
        return None
    return min(min(x, y, w - 1 - x, h - 1 - y) for x, y in cells)


acc = {}
edge = {"car": (10**9, -1), "pool": (10**9, -1)}
with Engine.load_path(sys.argv[3]) as e:
    off = Engine.load_path(OFF) if OFF else None
    w, h = e.frame_size()
    i = 0
    win = []
    for k in range(STEPS):
        while i < len(T) and T[i][0] == k:
            _, o, x, y, z, yaw = T[i]
            e.set_pose_target(o, x, y, z, yaw)
            if off:
                off.set_pose_target(o, x, y, z, yaw)
            i += 1
        e.step(1)
        if off:
            off.step(1)
        if not RA - 1 <= k <= RB:
            continue
        e.render()
        b = e.cells_bytes()
        cars = [] if QUICK else [(n % w, n // w) for n in range(w * h) if obj(b, n * CELL) in (LEAD, COMP)]
        m = margins(cars, w, h)
        if m is not None and m < edge["car"][0]:
            edge["car"] = (m, k)
        if off and not QUICK:
            if k % 10 == 0:
                off.render()
                c = off.cells_bytes()
                pool = []
                for n in range(w * h):
                    p = n * CELL
                    if obj(b, p) in (LEAD, COMP):
                        continue
                    if sum(abs(b[p + 4 + j] - c[p + 4 + j]) for j in range(3)) >= 30:
                        pool.append((n % w, n // w))
                m = margins(pool, w, h)
                if m is not None and m < edge["pool"][0]:
                    edge["pool"] = (m, k)
        win = (win + [b])[-3:]
        if len(win) < 3:
            continue
        a, b0, c = win
        r = p = cr = cp = 0
        for q in range(0, len(b0), CELL):
            ob = obj(b0, q)
            if ob == LEAD:
                cr += 1
            elif ob == COMP:
                cp += 1
            else:
                continue
            if a[q] == c[q] != b0[q] and obj(a, q) == ob == obj(c, q):
                if ob == LEAD:
                    r += 1
                else:
                    p += 1
        acc.setdefault(phase(k), []).append((r, p, cr, cp))  # k: frame after step k
    if off:
        off.close()
print(f"# frame {w}x{h}, steps {STEPS}, leader object {LEAD}, companion {COMP}")
for n, v in acc.items():
    rs = [x[0] for x in v]
    ps = [x[1] for x in v]
    print(f"{n:14s} n={len(v):4d} leader A-B-A/step mean {sum(rs)/len(v):5.1f} max {max(rs):3d}"
          f" (cells ~{sum(x[2] for x in v)//len(v)}) | companion mean {sum(ps)/len(v):5.1f}"
          f" max {max(ps):3d} (cells ~{sum(x[3] for x in v)//len(v)})")
print(f"min car margin to frame edge: {edge['car'][0]} cells (step {edge['car'][1]})")
if OFF:
    print(f"min headlamp-pool margin (every 10 steps, fg diff >= 30 vs lamps off): "
          f"{edge['pool'][0]} cells (step {edge['pool'][1]})")
