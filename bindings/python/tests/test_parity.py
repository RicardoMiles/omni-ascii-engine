"""F6: Python frames equal Rust `omni-cli render` frames cell for cell.

`omni-cli render SCENE --steps N --move X,Y,Z --format json` drives every
controlled entity and renders with the scene's own seed and camera; the
Python side does the same through the C ABI. Size, glyph, fg, bg, object
id and depth bits must all match, and the text must match byte for byte.
Skipped when target/release/omni-cli is not built."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import unittest
from pathlib import Path

from _support import REPO, needs_engine, scenes
from run_scene import controlled_ids

from omni_ascii import Engine
from omni_ascii.compare import CanonicalFrame, diff, from_cli_json

TARGET = Path(os.environ["CARGO_TARGET_DIR"]).resolve() if os.environ.get("CARGO_TARGET_DIR") else REPO / "target"
CLI = TARGET / "release" / ("omni-cli.exe" if sys.platform == "win32" else "omni-cli")
CASES = [(0, (0.0, 0.0, 0.0)), (60, (1.0, 0.0, 0.0)), (90, (0.0, -1.0, 0.0))]


def cli(scene, steps, move, fmt):
    args = [str(CLI), "render", str(scene), "--steps", str(steps), "--format", fmt]
    if any(move):
        args += ["--move", ",".join(repr(v) for v in move)]
    return subprocess.run(args, check=True, capture_output=True).stdout


@needs_engine
@unittest.skipUnless(CLI.is_file(), f"{CLI} not built")
class RustCliParityTests(unittest.TestCase):
    def test_full_frame_matches_rust(self):
        for scene in scenes():
            for steps, move in CASES:
                with self.subTest(scene=scene.name, steps=steps, move=move):
                    rust = from_cli_json(json.loads(cli(scene, steps, move, "json")))
                    rust_text = cli(scene, steps, move, "text")
                    with Engine.load_path(scene) as eng:
                        if any(move):
                            for i in controlled_ids(scene):
                                eng.set_input(i, *move)
                        eng.step(steps)
                        eng.render()
                        w, h = eng.frame_size()
                        py = CanonicalFrame(w, h, eng.cells_bytes())
                        py_text = eng.text().encode("utf-8")
                    self.assertEqual(diff(rust, py), [])
                    self.assertEqual(rust_text, py_text)


if __name__ == "__main__":
    unittest.main()
