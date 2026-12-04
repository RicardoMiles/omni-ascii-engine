"""core7 (R13-5) evidence: shipped Case A scenes, old top-8 cut (before) vs
every light evaluated (after = the all-lights reference).

Usage: python3 many_lights.py <libomni_ffi.dylib> <out dir> [16]
Scenes: lantern-lane, hill-corner (12 lights each as shipped); with "16",
lantern-lane plus 4 extra lights near the walker route (16 lights).
E1: walker moves, static camera, ticks 60..180. E2: tick 120, light 8
intensity 0.2 -> 3.0 over 60 renders. E3: tick 120, camera pans one cell
per render, 40 renders. Writes <out>/<scene>-<ex>.bin (cells, per frame).
Run from the repository root, one library per process."""
import json
import os
import sys
from pathlib import Path

lib, out = sys.argv[1], Path(sys.argv[2])
extra = len(sys.argv) > 3 and sys.argv[3] == "16"
os.environ["OMNI_FFI_LIB"] = os.path.abspath(lib)
sys.path.insert(0, "bindings/python")
from omni_ascii import Engine  # noqa: E402

out.mkdir(parents=True, exist_ok=True)
scenes = ["lantern-lane"] if extra else ["lantern-lane", "hill-corner"]
for name in scenes:
    path = Path(f"assets/scenes/{name}.json")
    if extra:
        src = json.loads(path.read_text())
        src["lights"] += [
            {"id": "x%d" % k, "pos": [4.5 + 0.9 * k, 4.0 + 0.5 * (k % 3), 1.2 + 0.4 * (k % 2)],
             "color": ["#ff9040", "#40c0ff", "#c060ff", "#ffffff"][k % 4],
             "intensity": 0.9, "radius": 4.5}
            for k in range(4)]
        # Scratch copy beside the scene so its relative asset paths resolve;
        # removed after loading.
        path = Path("assets/scenes/zz-core7-lantern-lane-16.json")
        path.write_text(json.dumps(src))
        name = "lantern-lane-16"
    with Engine.load_path(path) as e:
        print(name, "lights", e.light_count(), "size", e.frame_size())
        e.step(59)
        fr = []
        for _ in range(60, 181):
            e.step(1)
            e.render()
            fr.append(e.cells_bytes())
        (out / f"{name}-e1.bin").write_bytes(b"".join(fr))
    with Engine.load_path(path) as e:
        e.step(120)
        fr = []
        for k in range(61):
            e.light_set(8, True, 0.2 + 2.8 * k / 60)
            e.render()
            fr.append(e.cells_bytes())
        (out / f"{name}-e2.bin").write_bytes(b"".join(fr))
    with Engine.load_path(path) as e:
        e.step(120)
        fr = []
        for _ in range(41):
            e.render()
            fr.append(e.cells_bytes())
            e.camera_pan(1.0, 0.0)
        (out / f"{name}-e3.bin").write_bytes(b"".join(fr))
