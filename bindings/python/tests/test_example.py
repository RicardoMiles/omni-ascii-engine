"""The real example, end to end: run examples/run_scene.py as a script
under the interpreter running the tests (the default python3 included),
the way parity3.sh calls it. Catches API use that the interpreter does not
support, such as Path.write_text(newline=...) on Python 3.9."""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from _support import PY_ROOT, SCENES, needs_engine

EXAMPLE = PY_ROOT / "examples" / "run_scene.py"
SCENE = SCENES / "lantern-lane.json"
FRAMES = ("moved", "lamp-off", "lamp-on", "pan", "zoom", "reset", "after-error")


@needs_engine
class RunSceneExampleTests(unittest.TestCase):
    def test_example_runs_and_writes_every_frame(self):
        env = dict(os.environ)
        env["PYTHONPATH"] = os.pathsep.join(filter(None, [str(PY_ROOT), env.get("PYTHONPATH")]))
        env["PYTHONDONTWRITEBYTECODE"] = "1"
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            args = [sys.executable, str(EXAMPLE), str(SCENE), "--out", str(out), "--steps", "10", "--light", "lamp-door"]
            proc = subprocess.run(args, capture_output=True, text=True, env=env)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            run = json.loads((out / "run.json").read_text(encoding="utf-8"))
            self.assertEqual(run["python"], sys.version.split()[0])
            self.assertTrue(run["after_error_equals_reset"])
            for name in FRAMES:
                text = (out / f"{name}.txt").read_bytes()
                self.assertTrue(text, name)
                self.assertNotIn(b"\r", text, name)
                self.assertTrue((out / f"{name}.cells").is_file(), name)
            self.assertEqual((out / "lamp-on.cells").read_bytes(), (out / "moved.cells").read_bytes())
            self.assertNotEqual((out / "lamp-off.cells").read_bytes(), (out / "lamp-on.cells").read_bytes())


if __name__ == "__main__":
    unittest.main()


REPLAY = PY_ROOT / "examples" / "replay_targets.py"
FIXTURE = PY_ROOT.parents[1] / "crates" / "omni-ffi" / "tests" / "fixtures" / "replay"


@needs_engine
class ReplayExampleTests(unittest.TestCase):
    def test_replay_example_runs_on_the_fixture_script(self):
        env = dict(os.environ)
        env["PYTHONPATH"] = os.pathsep.join(filter(None, [str(PY_ROOT), env.get("PYTHONPATH")]))
        env["PYTHONDONTWRITEBYTECODE"] = "1"
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp)
            args = [sys.executable, str(REPLAY), str(FIXTURE / "drive.json"),
                    str(FIXTURE / "drive.targets"), str(out), "--every", "120",
                    "--lamp", "2", "5", "2.5", "2.5", "--mounted", "1", "--static", "0"]
            proc = subprocess.run(args, capture_output=True, text=True, env=env)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            names = sorted(p.stem for p in out.glob("*.cells"))
            self.assertEqual(names, ["after-error", "lamp-moved", "r00000", "r00120", "r00240"])
            self.assertNotEqual((out / "r00000.cells").read_bytes(), (out / "r00240.cells").read_bytes())
            self.assertEqual((out / "lamp-moved.cells").read_bytes(), (out / "after-error.cells").read_bytes())
