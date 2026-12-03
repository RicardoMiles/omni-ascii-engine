"""The F6 parity scenario through the Python binding.

Mirrors bindings/cpp/examples/scene_example.cpp and
crates/omni-ffi/tests/ffi_parity.rs step for step:

  0-start    after load (no extra render)
  1-moved    step N, set_input(obj, 1, 0.5, 0), step N, render
  2-lamp-off light 0 off at 1.0 (only if the scene has lights), render
  3-lamp-on  light 0 on at 2.0 (only if lights), render
  4-panzoom  pan(4, -2), zoom(1.25), render
  5-reset    camera reset, render

Writes <out>/py-<stage>.txt and <out>/py-<stage>.cells in the same
"omni-cells v1" text dump the Rust and C++ sides write, so all three can be
compared with cmp. Then shows an error case, close twice, use after close.

    python parity_scenario.py <scene.json> <object-id> <steps> <out-dir>
"""

from __future__ import annotations

import sys
from pathlib import Path

from omni_ascii import Engine, EngineClosedError, NotFoundError, OmniError
from omni_ascii.compare import CanonicalFrame, to_cells_v1


def main(argv: list[str]) -> int:
    if len(argv) != 4:
        print(__doc__.strip().splitlines()[-1], file=sys.stderr)
        return 2
    scene, obj, steps, out = argv[0], int(argv[1]), int(argv[2]), Path(argv[3])
    out.mkdir(parents=True, exist_ok=True)

    def write(eng: Engine, stage: str) -> None:
        w, h = eng.frame_size()
        (out / f"py-{stage}.txt").write_bytes(eng.text().encode("utf-8"))
        (out / f"py-{stage}.cells").write_bytes(to_cells_v1(CanonicalFrame(w, h, eng.cells_bytes())))

    try:
        Engine.load_path(out / "does-not-exist.json")
    except OmniError as e:
        print(f"expected error: {type(e).__name__} {e.status_name} ({e.status}): {e.message}")
    else:
        print("expected an error", file=sys.stderr)
        return 1

    with Engine.load_path(scene) as eng:
        w, h = eng.frame_size()
        lights = eng.light_count()
        print(f"loaded {scene}: {w}x{h} cells, {lights} lights")
        write(eng, "0-start")
        eng.step(steps)
        eng.set_input(obj, 1.0, 0.5, 0.0)
        eng.step(steps)
        eng.render()
        write(eng, "1-moved")
        if lights > 0:
            eng.light_set(0, False, 1.0)
        eng.render()
        write(eng, "2-lamp-off")
        if lights > 0:
            eng.light_set(0, True, 2.0)
        eng.render()
        write(eng, "3-lamp-on")
        eng.camera_pan(4.0, -2.0)
        eng.camera_zoom(1.25)
        eng.render()
        write(eng, "4-panzoom")
        eng.camera_reset()
        eng.render()
        write(eng, "5-reset")
        print(f"tick {eng.tick()}, frames written to {out}")
        try:
            eng.set_input(0xFFFFFFF0, 1.0, 0.0, 0.0)
        except NotFoundError as e:
            print(f"expected error: {e.status_name}: {e.message}")
    eng.close()
    try:
        eng.render()
    except EngineClosedError as e:
        print(f"closed twice; use after close: {type(e).__name__}: {e}")
    print("engine released")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
