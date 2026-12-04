"""ABI v1 revision 1 (ADR 0007): driven pose target and entity pose
through the Python binding, on an inline v3 scene."""

from __future__ import annotations

import ctypes
import json
import math
import unittest

from _support import needs_engine

import omni_ascii
from omni_ascii import Engine, InvalidArgumentError, NotFoundError

SCENE = {
    "schema": "omni-scene",
    "version": 3,
    "name": "py-pose",
    "world": {"min": [-20, -20, -1], "max": [20, 20, 6]},
    "palette": ["#000000", "#ffffff"],
    "materials": [
        {
            "id": "m",
            "top": {"glyph": "#", "fg": 1, "bg": 0},
            "side_x": {"glyph": "|", "fg": 1, "bg": 0},
            "side_y": {"glyph": "-", "fg": 1, "bg": 0},
        }
    ],
    "entities": [
        {"id": "ground", "material": "m", "min": [-20, -20, -1], "max": [20, 20, 0], "kind": "decor"},
        {
            "id": "car",
            "material": "m",
            "min": [-2, -1, 0],
            "max": [2, 1, 1],
            "motion": {"type": "driven", "speed": 3, "turn_rate_deg": 90},
        },
    ],
}


class LayoutTests(unittest.TestCase):
    def test_pose_struct_is_16_bytes(self):
        self.assertEqual(ctypes.sizeof(omni_ascii.OmniPose), 16)
        self.assertEqual(omni_ascii.ABI_REVISION, 1)


@needs_engine
class PoseTests(unittest.TestCase):
    def test_revision(self):
        self.assertEqual(omni_ascii.abi_version(), 1)
        self.assertEqual(omni_ascii.abi_revision(), 1)

    def test_driven_car_reaches_its_target_pose(self):
        with Engine.load_json(json.dumps(SCENE)) as eng:
            self.assertEqual(eng.entity_pose(1), (0.0, 0.0, 0.0, 0.0))
            eng.set_pose_target(1, 0.0, 3.0, 0.0, math.pi / 2)
            eng.step(120)
            x, y, z, yaw = eng.entity_pose(1)
            self.assertAlmostEqual(y, 3.0, places=3)
            self.assertAlmostEqual(yaw, math.pi / 2, places=3)

    def test_errors(self):
        with Engine.load_json(json.dumps(SCENE)) as eng:
            with self.assertRaises(InvalidArgumentError):
                eng.set_pose_target(0, 0.0, 0.0, 0.0, 0.0)  # ground is not driven
            with self.assertRaises(NotFoundError):
                eng.set_pose_target(9, 0.0, 0.0, 0.0, 0.0)
            with self.assertRaises(InvalidArgumentError):
                eng.set_pose_target(1, math.nan, 0.0, 0.0, 0.0)
            with self.assertRaises(NotFoundError):
                eng.entity_pose(9)
            with self.assertRaises(NotFoundError):
                eng.light_set_pos(0, 0.0, 0.0, 0.0)  # scene has no lights

    def test_light_set_pos(self):
        scene = dict(SCENE)
        scene["lights"] = [
            {"pos": [5, 5, 3], "color": "#ffffff", "intensity": 1, "radius": 6},
            {
                "pos": [0, 0, 0],
                "color": "#ffffff",
                "intensity": 1,
                "radius": 6,
                "mount": {"entity": "car", "offset": [2, 0, 0.5]},
            },
        ]
        with Engine.load_json(json.dumps(scene)) as eng:
            eng.light_set_pos(0, -5.0, 2.0, 3.0)
            with self.assertRaises(InvalidArgumentError):
                eng.light_set_pos(1, 0.0, 0.0, 0.0)  # mounted


if __name__ == "__main__":
    unittest.main()
