"""Drive one scene through the Python binding and save every frame.

Shared binding scenario; bindings/cpp/examples/scene_example.cpp and the
Rust reference crates/omni-ffi/tests/ffi_parity.rs run the same stages and
write the same files (bindings/python/parity3.sh compares all three):
  1. load the scene file (its own `seed`; the ABI has no seed override)
  2. set_input(id, MOVE) for every controlled entity, step STEPS, render -> "moved"
  3. if the scene has lights: light_set(LIGHT, off, INTENSITY), render -> "lamp-off";
     light_set(LIGHT, on, INTENSITY), render -> "lamp-on". LIGHT is --light,
     an index or a scene light id such as lamp-door (default 0, the moon in
     lantern-lane and hill-corner); INTENSITY defaults to that light's scene
     intensity, so "lamp-on" should equal "moved")
  4. camera_pan(PAN), render -> "pan"; camera_zoom(ZOOM), render -> "zoom";
     camera_reset(), render -> "reset"
  5. error case: set_input(unknown id) must raise NotFoundError; the engine
     keeps working (tick unchanged, render -> "after-error" == "reset")
  6. close() twice; any later call raises EngineClosedError

Each frame NAME is written as NAME.txt (text), NAME.cells + NAME.size
(raw OmniCell records, see omni_ascii.compare), plus run.json.

    python bindings/python/examples/run_scene.py assets/scenes/spatial-test.json \
        --out docs/reports/engine-delivery/python/spatial-test
"""

from __future__ import annotations

import argparse
import json
import platform
import sys
from pathlib import Path

from omni_ascii import Engine, EngineClosedError, NotFoundError, library_path
from omni_ascii.compare import CanonicalFrame, summary, write


def controlled_ids(scene_path: Path) -> list[int]:
    """Object ids of controlled entities. Ids are entity indices in scene
    order (omni-core `World::add`). shortcut: read from the scene JSON
    because ABI v1 cannot list entities; replace if the ABI gains that."""
    doc = json.loads(scene_path.read_text(encoding="utf-8"))
    return [
        i
        for i, e in enumerate(doc.get("entities", []))
        if (e.get("motion") or {}).get("type") == "controlled"
    ]


def light_index(scene_path: Path, light: str) -> int:
    """Light index from an index or a scene light id. Ids are looked up in
    the scene's `lights` array, whose order is the ABI light index."""
    if light.isdigit():
        return int(light)
    lights = json.loads(scene_path.read_text(encoding="utf-8")).get("lights") or []
    for i, spec in enumerate(lights):
        if spec.get("id") == light:
            return i
    raise SystemExit(f"no light with id {light!r} in {scene_path}")


def light_intensity(scene_path: Path, index: int) -> float | None:
    """Scene intensity of light INDEX, used to switch it back on unchanged.
    shortcut: read from the scene JSON because ABI v1 has no light getter."""
    lights = json.loads(scene_path.read_text(encoding="utf-8")).get("lights") or []
    return float(lights[index].get("intensity", 1.0)) if index < len(lights) else None


def floats(s: str) -> list[float]:
    return [float(v) for v in s.split(",")]


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("scene", type=Path)
    ap.add_argument("--out", type=Path, required=True)
    ap.add_argument("--ids", type=lambda v: [int(x) for x in v.split(",") if x],
                    default=None, help="controlled ids, e.g. 4,7 (default: from the scene)")
    ap.add_argument("--steps", type=int, default=60)
    ap.add_argument("--move", type=floats, default=[1.0, 0.0, 0.0], help="X,Y,Z")
    ap.add_argument("--pan", type=floats, default=[4.0, -2.0], help="DX,DY cells")
    ap.add_argument("--zoom", type=float, default=1.5)
    ap.add_argument("--light", default="0",
                    help="light index or scene light id for the lamp stages (default 0)")
    ap.add_argument("--intensity", type=float, default=None, help="default: that light's scene value")
    args = ap.parse_args(argv)

    args.out.mkdir(parents=True, exist_ok=True)
    frames: dict[str, dict] = {}
    log: list[str] = []

    def snap(eng: Engine, name: str) -> None:
        eng.render()
        w, h = eng.frame_size()
        text = eng.text()
        canon = CanonicalFrame(w, h, eng.cells_bytes())
        # open(newline="") keeps "\n" on every OS; Path.write_text has no
        # newline argument before Python 3.10 (pyproject allows >=3.9).
        with open(args.out / f"{name}.txt", "w", encoding="utf-8", newline="") as f:
            f.write(text)
        write(canon, args.out / f"{name}.cells")
        frames[name] = {"tick": eng.tick(), "size": [w, h], **summary(canon)}
        log.append(f"render -> {name} tick={eng.tick()} {w}x{h}")

    ids = controlled_ids(args.scene) if args.ids is None else args.ids
    light = light_index(args.scene, args.light)
    if args.intensity is None:
        args.intensity = light_intensity(args.scene, light)
    eng = Engine.load_path(args.scene)
    with eng:
        log.append(f"load {args.scene} lights={eng.light_count()} controlled={ids}")
        for i in ids:
            eng.set_input(i, *args.move)
        eng.step(args.steps)
        snap(eng, "moved")

        if eng.light_count() > 0:
            eng.light_set(light, False, args.intensity)
            snap(eng, "lamp-off")
            eng.light_set(light, True, args.intensity)
            snap(eng, "lamp-on")
            cells = {k: (args.out / f"{k}.cells").read_bytes() for k in ("moved", "lamp-off", "lamp-on")}
            log.append(f"lamp-off differs from lamp-on: {cells['lamp-off'] != cells['lamp-on']}")
            log.append(f"lamp-on equals moved (light restored): {cells['lamp-on'] == cells['moved']}")

        eng.camera_pan(*args.pan)
        snap(eng, "pan")
        eng.camera_zoom(args.zoom)
        snap(eng, "zoom")
        eng.camera_reset()
        snap(eng, "reset")

        tick = eng.tick()
        try:
            eng.set_input(1_000_000, 1.0, 0.0, 0.0)
        except NotFoundError as e:
            log.append(f"error case: {type(e).__name__} status={e.status} {e}")
        else:
            raise SystemExit("expected NotFoundError for an unknown object id")
        if eng.tick() != tick:
            raise SystemExit("tick changed after a failed call")
        snap(eng, "after-error")

    eng.close()  # second close: no-op
    try:
        eng.tick()
    except EngineClosedError as e:
        log.append(f"use after close: {type(e).__name__} {e}")
    else:
        raise SystemExit("expected EngineClosedError after close")

    same = (args.out / "reset.cells").read_bytes() == (args.out / "after-error.cells").read_bytes()
    manifest = {
        "scene": str(args.scene),
        "library": library_path(),
        "python": sys.version.split()[0],
        "platform": f"{platform.system()} {platform.release()} {platform.machine()}",
        "params": {
            "steps": args.steps,
            "move": args.move,
            "controlled_ids": ids,
            "pan": args.pan,
            "zoom": args.zoom,
            "light": light,
            "intensity": args.intensity,
        },
        "frames": frames,
        "after_error_equals_reset": same,
        "log": log,
    }
    (args.out / "run.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    print("\n".join(log))
    print(f"wrote {len(frames)} frames to {args.out}")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())
