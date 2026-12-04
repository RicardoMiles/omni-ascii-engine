"""Case B replay (B5): replay a pose-target script (`omni-pose-targets 1`,
written by examples/case_b_follow.rs) through the Python binding and save
every snapshot. Same stages and file format as
bindings/cpp/examples/replay_example.cpp and the Rust reference in
crates/omni-ffi/tests/ffi_replay.rs (see its header for the stages);
bindings/python/replay3.sh compares all three.

    python bindings/python/examples/replay_targets.py SCENE TARGETS OUT \
        [--every 60] [--lamp I X Y Z] [--mounted M] [--static S]

Numbers are parsed with `float()` and passed as ctypes `c_float`: the script
prints each f32 as a decimal that reads back to the same f32, so Python's
f64 step rounds to the same value. The controller is never re-run here.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from omni_ascii import Engine, EngineClosedError, InvalidArgumentError, NotFoundError
from omni_ascii.compare import CanonicalFrame, write


def read_targets(path: Path) -> list[tuple[int, int, float, float, float, float]]:
    lines = path.read_text(encoding="utf-8").splitlines()
    if not lines or not lines[0].startswith("omni-pose-targets 1"):
        raise SystemExit(f"{path}: not an omni-pose-targets 1 script")
    out = []
    for line in lines[1:]:
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        s, o, x, y, z, w = line.split()
        out.append((int(s), int(o), float(x), float(y), float(z), float(w)))
    return out


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("scene", type=Path)
    ap.add_argument("targets", type=Path)
    ap.add_argument("out", type=Path)
    ap.add_argument("--every", type=int, default=60)
    ap.add_argument("--lamp", nargs=4, default=None, metavar=("I", "X", "Y", "Z"))
    ap.add_argument("--mounted", type=int, default=None)
    ap.add_argument("--static", type=int, default=None)
    args = ap.parse_args(argv)
    targets = read_targets(args.targets)
    if not targets or args.every <= 0:
        raise SystemExit("empty script or bad --every")
    steps = targets[-1][0] + 1
    args.out.mkdir(parents=True, exist_ok=True)

    def snap(eng: Engine, name: str) -> None:
        eng.render()
        w, h = eng.frame_size()
        with open(args.out / f"{name}.txt", "w", encoding="utf-8", newline="") as f:
            f.write(eng.text())
        write(CanonicalFrame(w, h, eng.cells_bytes()), args.out / f"{name}.cells")

    def expect(exc: type, what: str, fn) -> None:
        try:
            fn()
        except exc as e:
            print(f"error case {what}: {type(e).__name__} {e}")
            return
        raise SystemExit(f"expected {exc.__name__} for {what}")

    eng = Engine.load_path(args.scene)
    with eng:
        snap(eng, "r00000")
        i = 0
        for k in range(steps):
            while i < len(targets) and targets[i][0] == k:
                _, obj, x, y, z, yaw = targets[i]
                eng.set_pose_target(obj, x, y, z, yaw)
                i += 1
            eng.step(1)
            if (k + 1) % args.every == 0 or k + 1 == steps:
                snap(eng, f"r{k + 1:05d}")
        if args.lamp is not None:
            li, lx, ly, lz = args.lamp
            eng.light_set_pos(int(li), float(lx), float(ly), float(lz))
            snap(eng, "lamp-moved")
        tick = eng.tick()
        if args.mounted is not None:
            expect(InvalidArgumentError, "mounted light move",
                   lambda: eng.light_set_pos(args.mounted, 0.0, 0.0, 0.0))
        if args.static is not None:
            expect(InvalidArgumentError, "static pose target",
                   lambda: eng.set_pose_target(args.static, 0.0, 0.0, 0.0, 0.0))
        expect(NotFoundError, "unknown object",
               lambda: eng.set_pose_target(1_000_000, 0.0, 0.0, 0.0, 0.0))
        if eng.tick() != tick:
            raise SystemExit("tick changed after failed calls")
        snap(eng, "after-error")
    eng.close()  # second close: no-op
    expect(EngineClosedError, "use after close", eng.tick)
    print(f"replayed {len(targets)} targets over {steps} steps into {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
