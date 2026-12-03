"""ABI declarations, layout and the status/exception mapping."""

from __future__ import annotations

import ctypes
import unittest

from _support import needs_library

import omni_ascii
from omni_ascii import _native as n
from omni_ascii.errors import error_for

ADR_0006_SYMBOLS = {
    "omni_abi_version",
    "omni_status_name",
    "omni_last_error_message",
    "omni_engine_load_scene_path",
    "omni_engine_load_scene_json",
    "omni_engine_destroy",
    "omni_engine_step",
    "omni_engine_tick",
    "omni_engine_set_input",
    "omni_engine_camera_pan",
    "omni_engine_camera_zoom",
    "omni_engine_camera_reset",
    "omni_engine_light_count",
    "omni_engine_light_set",
    "omni_engine_render",
    "omni_engine_frame_size",
    "omni_engine_frame_read_cells",
    "omni_engine_frame_read_text",
}


class LayoutTests(unittest.TestCase):
    def test_cell_layout_matches_abi(self):
        self.assertEqual(ctypes.sizeof(n.OmniCell), 16)
        self.assertEqual(ctypes.alignment(n.OmniCell), 4)
        for field, offset in n.CELL_OFFSETS.items():
            self.assertEqual(getattr(n.OmniCell, field).offset, offset, field)

    def test_declares_exactly_the_v1_symbols(self):
        self.assertEqual(set(n.SYMBOLS), ADR_0006_SYMBOLS)


class ErrorMappingTests(unittest.TestCase):
    def test_each_status_maps_to_its_exception(self):
        cases = {
            n.OMNI_E_NULL: omni_ascii.NullPointerError,
            n.OMNI_E_INVALID_ARG: omni_ascii.InvalidArgumentError,
            n.OMNI_E_SCENE: omni_ascii.SceneError,
            n.OMNI_E_IO: omni_ascii.OmniIOError,
            n.OMNI_E_BUFFER_TOO_SMALL: omni_ascii.BufferTooSmallError,
            n.OMNI_E_NOT_FOUND: omni_ascii.NotFoundError,
            n.OMNI_E_PANIC: omni_ascii.PanicError,
            n.OMNI_E_UNIMPLEMENTED: omni_ascii.UnimplementedError,
        }
        for status, cls in cases.items():
            e = error_for(status, "NAME", "msg")
            self.assertIs(type(e), cls)
            self.assertIsInstance(e, omni_ascii.OmniError)
            self.assertEqual((e.status, e.message), (status, "msg"))
            self.assertEqual(str(e), "NAME: msg")

    def test_unknown_status_is_base_error(self):
        self.assertIs(type(error_for(12345, "OMNI_E_UNKNOWN", "")), omni_ascii.OmniError)

    def test_stdlib_bases(self):
        self.assertTrue(issubclass(omni_ascii.InvalidArgumentError, ValueError))
        self.assertTrue(issubclass(omni_ascii.OmniIOError, OSError))
        self.assertTrue(issubclass(omni_ascii.NotFoundError, LookupError))
        self.assertTrue(issubclass(omni_ascii.EngineClosedError, ValueError))


@needs_library
class LibraryTests(unittest.TestCase):
    def test_abi_version(self):
        self.assertEqual(omni_ascii.abi_version(), omni_ascii.ABI_VERSION)

    def test_status_names(self):
        self.assertEqual(omni_ascii.status_name(0), "OMNI_OK")
        self.assertEqual(omni_ascii.status_name(3), "OMNI_E_SCENE")
        self.assertEqual(omni_ascii.status_name(99), "OMNI_E_UNIMPLEMENTED")
        self.assertEqual(omni_ascii.status_name(12345), "OMNI_E_UNKNOWN")

    def test_engine_cannot_be_constructed_directly(self):
        with self.assertRaises(TypeError):
            omni_ascii.Engine()

    def test_nul_in_path_rejected_before_call(self):
        with self.assertRaises(omni_ascii.InvalidArgumentError):
            omni_ascii.Engine.load_path("a\0b.json")


if __name__ == "__main__":
    unittest.main()
