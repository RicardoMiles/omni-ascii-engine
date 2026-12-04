"""Engine behaviour against the real library: errors, lifetime, buffers,
determinism and that controls change the frame. Skipped while the library
is missing or only the ABI skeleton."""

from __future__ import annotations

import ctypes
import gc
import json
import math
import tempfile
import unittest
from ctypes import byref, c_size_t
from pathlib import Path

from _support import V1_SCENE, V2_MISSING_LIB_SCENE, V2_USES_SCENE, needs_engine, scenes
from run_scene import controlled_ids, light_index, light_intensity

import omni_ascii
from omni_ascii import Engine
from omni_ascii import _native as n

NAN, INF = math.nan, math.inf


def run(scene, steps=30, move=(1.0, 0.0, 0.0)) -> Engine:
    eng = Engine.load_path(scene)
    for i in controlled_ids(scene):
        eng.set_input(i, *move)
    eng.step(steps)
    eng.render()
    return eng


@needs_engine
class LoadErrorTests(unittest.TestCase):
    def assert_error(self, cls, fn):
        with self.assertRaises(cls) as cm:
            fn()
        self.assertTrue(cm.exception.message, "last-error message is empty")
        return cm.exception

    def test_missing_file(self):
        self.assert_error(omni_ascii.OmniIOError, lambda: Engine.load_path(V1_SCENE.with_name("nope.json")))

    def test_empty_path(self):
        self.assert_error(omni_ascii.OmniError, lambda: Engine.load_path(""))

    def test_invalid_json(self):
        self.assert_error(omni_ascii.SceneError, lambda: Engine.load_json("{ not json"))

    def test_invalid_scene(self):
        self.assert_error(omni_ascii.SceneError, lambda: Engine.load_json('{"schema":"omni-scene","version":1}'))

    def test_invalid_utf8(self):
        e = self.assert_error(omni_ascii.OmniError, lambda: Engine.load_json(b"\xff\xfe{}"))
        self.assertIn(type(e), (omni_ascii.InvalidArgumentError, omni_ascii.SceneError))

    @unittest.skipUnless(V2_MISSING_LIB_SCENE.is_file(), "v2 fixture missing")
    def test_v2_missing_asset_library(self):
        e = self.assert_error(omni_ascii.OmniError, lambda: Engine.load_path(V2_MISSING_LIB_SCENE))
        self.assertIn(type(e), (omni_ascii.OmniIOError, omni_ascii.SceneError))
        self.assertIn("missing-lib.json", e.message)

    @unittest.skipUnless(V2_USES_SCENE.is_file(), "v2 fixture missing")
    def test_v2_uses_not_resolved_from_json(self):
        # load_json does not resolve `uses`, so the asset reference fails.
        self.assert_error(omni_ascii.SceneError, lambda: Engine.load_json(V2_USES_SCENE.read_text()))

    def test_load_json_matches_load_path_for_v1(self):
        with Engine.load_path(V1_SCENE) as a, Engine.load_json(V1_SCENE.read_text()) as b:
            a.render()
            b.render()
            self.assertTrue(a.cells_bytes() == b.cells_bytes(), "frames differ")


@needs_engine
class CallErrorTests(unittest.TestCase):
    def setUp(self):
        self.eng = Engine.load_path(V1_SCENE)
        self.addCleanup(self.eng.close)

    def assert_recovers(self):
        self.eng.step(1)
        self.eng.render()
        self.assertGreater(len(self.eng.text()), 0)

    def test_non_finite_camera_and_input(self):
        calls = [
            lambda: self.eng.camera_zoom(NAN),
            lambda: self.eng.camera_zoom(INF),
            lambda: self.eng.camera_pan(NAN, 0.0),
            lambda: self.eng.camera_pan(0.0, INF),
        ]
        ids = controlled_ids(V1_SCENE)
        if ids:
            calls.append(lambda: self.eng.set_input(ids[0], NAN, 0.0, 0.0))
        for call in calls:
            with self.assertRaises(omni_ascii.InvalidArgumentError) as cm:
                call()
            self.assertTrue(cm.exception.message)
        self.assert_recovers()

    def test_unknown_object_and_light(self):
        with self.assertRaises(omni_ascii.NotFoundError) as cm:
            self.eng.set_input(1_000_000, 1.0, 0.0, 0.0)
        self.assertTrue(cm.exception.message)
        with self.assertRaises(omni_ascii.NotFoundError):
            self.eng.light_set(self.eng.light_count(), True, 1.0)
        self.assert_recovers()

    def test_out_of_range_ints_rejected_in_python(self):
        for call in (
            lambda: self.eng.step(-1),
            lambda: self.eng.step(2**32),
            lambda: self.eng.set_input(-1, 0, 0, 0),
            lambda: self.eng.light_set(-1, True, 1.0),
        ):
            with self.assertRaises(omni_ascii.InvalidArgumentError):
                call()
        self.assertEqual(self.eng.tick(), 0)

    def test_failed_call_does_not_change_tick(self):
        self.eng.step(3)
        with self.assertRaises(omni_ascii.NotFoundError):
            self.eng.set_input(1_000_000, 1.0, 0.0, 0.0)
        self.assertEqual(self.eng.tick(), 3)


@needs_engine
class LifetimeTests(unittest.TestCase):
    def test_close_twice_and_use_after_close(self):
        eng = Engine.load_path(V1_SCENE)
        self.assertFalse(eng.closed)
        eng.close()
        eng.close()
        self.assertTrue(eng.closed)
        for call in (
            lambda: eng.step(1),
            eng.tick,
            eng.render,
            eng.text,
            eng.cells,
            eng.frame_size,
            eng.light_count,
            eng.camera_reset,
            lambda: eng.camera_pan(1, 1),
            lambda: eng.camera_zoom(2),
            lambda: eng.set_input(0, 1, 0, 0),
            lambda: eng.light_set(0, True, 1.0),
        ):
            with self.assertRaises(omni_ascii.EngineClosedError):
                call()
        with self.assertRaises(omni_ascii.EngineClosedError):
            with eng:
                pass

    def test_context_manager_closes_once_even_on_error(self):
        with self.assertRaises(RuntimeError):
            with Engine.load_path(V1_SCENE) as eng:
                eng.step(1)
                raise RuntimeError("boom")
        self.assertTrue(eng.closed)
        eng.close()

    def test_repeated_create_render_destroy(self):
        for _ in range(50):
            with Engine.load_path(V1_SCENE) as eng:
                eng.step(1)
                eng.render()
                eng.cells()

    def test_unclosed_engine_is_finalized(self):
        eng = Engine.load_path(V1_SCENE)
        del eng
        gc.collect()  # __del__ safety net must not raise


@needs_engine
class BufferTests(unittest.TestCase):
    def test_sizes_and_text_matches_cells(self):
        for scene in scenes():
            with self.subTest(scene=scene.name), run(scene) as eng:
                w, h = eng.frame_size()
                self.assertGreater(w * h, 0)
                cells = eng.cells()
                self.assertEqual(len(cells), w * h)
                text = eng.text()
                # to_text ends every row with "\n", including the last.
                self.assertTrue(text.endswith("\n"))
                rows = text.split("\n")[:-1]
                self.assertEqual(len(rows), h)
                self.assertTrue(all(len(r) == w for r in rows))
                self.assertEqual(text.replace("\n", "").encode("ascii"), bytes(c.glyph for c in cells))
                self.assertTrue(all(c.reserved == 0 for c in cells))
                for c in cells:
                    if c.object == n.NO_OBJECT:
                        self.assertTrue(math.isinf(c.depth))
                    else:
                        self.assertTrue(math.isfinite(c.depth))

    def test_raw_too_small_buffers_report_size_and_write_nothing(self):
        lib = omni_ascii.load_library()
        with run(V1_SCENE) as eng:
            w, h = eng.frame_size()
            handle = eng._handle

            buf = ctypes.create_string_buffer(b"\xab" * 8, 8)
            needed = c_size_t(0)
            st = lib.omni_engine_frame_read_text(handle, buf, 4, byref(needed))
            self.assertEqual(st, n.OMNI_E_BUFFER_TOO_SMALL)
            self.assertEqual(needed.value, w * h + h)
            self.assertEqual(buf.raw, b"\xab" * 8)

            sentinel = n.OmniCell(glyph=0xAB, object=0x12345678, depth=-1.0)
            cells = (n.OmniCell * 2)(sentinel, sentinel)
            written = c_size_t(0)
            st = lib.omni_engine_frame_read_cells(handle, cells, 1, byref(written))
            self.assertEqual(st, n.OMNI_E_BUFFER_TOO_SMALL)
            self.assertEqual(written.value, w * h)
            self.assertEqual(bytes(cells), bytes(sentinel) * 2)

            # Provoke an error, then read its message through a 4-byte buffer.
            st = lib.omni_engine_set_input(handle, 1_000_000, 1.0, 0.0, 0.0)
            self.assertEqual(st, n.OMNI_E_NOT_FOUND)
            small = ctypes.create_string_buffer(b"\xab" * 4, 4)
            st = lib.omni_last_error_message(small, 4, byref(needed))
            self.assertEqual(st, n.OMNI_E_BUFFER_TOO_SMALL)
            self.assertGreater(needed.value, 4)
            self.assertEqual(small.raw, b"\xab" * 4)

    def test_null_out_pointers_are_errors(self):
        lib = omni_ascii.load_library()
        with run(V1_SCENE) as eng:
            self.assertEqual(lib.omni_engine_tick(eng._handle, None), n.OMNI_E_NULL)
            self.assertEqual(lib.omni_engine_step(None, 1), n.OMNI_E_NULL)
        lib.omni_engine_destroy(None)  # null is a no-op


@needs_engine
class DeterminismAndControlTests(unittest.TestCase):
    def test_same_ops_same_frame(self):
        for scene in scenes():
            with self.subTest(scene=scene.name), run(scene, 45) as a, run(scene, 45) as b:
                self.assertEqual(a.tick(), 45)
                self.assertEqual(a.frame_size(), b.frame_size())
                self.assertTrue(a.cells_bytes() == b.cells_bytes(), "frames differ")
                self.assertEqual(a.text(), b.text())

    def test_movement_changes_frame(self):
        for scene in scenes():
            if not controlled_ids(scene):
                continue
            with self.subTest(scene=scene.name), run(scene, 0) as still, run(scene, 60) as moved:
                self.assertTrue(still.cells_bytes() != moved.cells_bytes(), "movement did not change the frame")

    def test_camera_pan_zoom_reset(self):
        for scene in scenes():
            with self.subTest(scene=scene.name), run(scene, 0) as eng:
                base = eng.cells_bytes()
                eng.camera_pan(4.0, -2.0)
                eng.render()
                panned = eng.cells_bytes()
                eng.camera_zoom(1.5)
                eng.render()
                zoomed = eng.cells_bytes()
                eng.camera_reset()
                eng.render()
                self.assertTrue(base != panned, "pan did not change the frame")
                self.assertTrue(panned != zoomed, "zoom did not change the frame")
                self.assertTrue(base == eng.cells_bytes(), "reset did not restore the frame")

    def test_light_toggle_changes_frame(self):
        lit = [s for s in scenes() if self._lights(s)]
        if not lit:
            self.skipTest("no scene with lights yet")
        for scene in lit:
            with self.subTest(scene=scene.name), run(scene, 0) as eng:
                on = eng.cells_bytes()
                eng.light_set(0, False, light_intensity(scene, 0))
                eng.render()
                off = eng.cells_bytes()
                eng.light_set(0, True, light_intensity(scene, 0))
                eng.render()
                self.assertTrue(on != off, "light 0 off did not change the frame")
                self.assertTrue(on == eng.cells_bytes(), "light 0 back on did not restore the frame")

    @staticmethod
    def _lights(scene) -> int:
        with Engine.load_path(scene) as eng:
            return eng.light_count()


class LightChoice(unittest.TestCase):
    """run_scene --light: an index, or a scene light id looked up in order."""

    def test_index_or_id(self):
        lights = [{"id": "moon", "intensity": 0.5}, {"intensity": 1.0}, {"id": "lamp-door", "intensity": 1.8}]
        with tempfile.TemporaryDirectory() as d:
            scene = Path(d) / "s.json"
            scene.write_text(json.dumps({"lights": lights}), encoding="utf-8")
            self.assertEqual(light_index(scene, "0"), 0)
            self.assertEqual(light_index(scene, "lamp-door"), 2)
            self.assertEqual(light_intensity(scene, 2), 1.8)
            self.assertIsNone(light_intensity(scene, 3))
            with self.assertRaises(SystemExit):
                light_index(scene, "no-such-light")


if __name__ == "__main__":
    unittest.main()
