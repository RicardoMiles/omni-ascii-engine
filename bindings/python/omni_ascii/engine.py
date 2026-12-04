"""`Engine`: one loaded scene behind an omni-ffi `OmniEngine*` handle."""

from __future__ import annotations

import ctypes
import os
import threading
from ctypes import byref, c_size_t, c_uint16, c_uint32, c_uint64, c_void_p
from typing import Any

from . import _native as n
from .errors import (
    EngineClosedError,
    InvalidArgumentError,
    OmniError,
    UnimplementedError,
    error_for,
)

_U32_MAX = 0xFFFF_FFFF

_lib_lock = threading.Lock()
_lib: ctypes.CDLL | None = None


def load_library(path: str | os.PathLike[str] | None = None) -> ctypes.CDLL:
    """Open (once per process) and return the omni-ffi library.

    The first call fixes which file is used: `path`, else `$OMNI_FFI_LIB`,
    else the nearest `target/release` build. Later calls return the same
    library; passing a different `path` then raises `RuntimeError`."""
    global _lib
    with _lib_lock:
        if _lib is None:
            _lib = n.open_library(path)
        elif path is not None and n.find_library(path).resolve() != _lib._omni_path.resolve():
            raise RuntimeError(f"omni-ffi already loaded from {_lib._omni_path}")
        return _lib


def library_path() -> str:
    """File path of the loaded library (loads it if needed)."""
    return str(load_library()._omni_path)


def abi_revision() -> int:
    """Additive ABI v1 revision of the loaded library (0 if it predates
    `omni_abi_revision`)."""
    lib = load_library()
    fn = getattr(lib, "omni_abi_revision", None)
    return int(fn()) if fn is not None else 0


def abi_version() -> int:
    """ABI version reported by the library."""
    return int(load_library().omni_abi_version())


def status_name(status: int) -> str:
    """ABI name of a status code (``"OMNI_E_UNKNOWN"`` for unknown codes)."""
    return load_library().omni_status_name(status).decode("ascii")


def _last_error(lib: ctypes.CDLL) -> str:
    size = 256
    for _ in range(2):
        buf = ctypes.create_string_buffer(size)
        needed = c_size_t(0)
        st = lib.omni_last_error_message(buf, size, byref(needed))
        if st == n.OMNI_OK:
            return buf.value.decode("utf-8", errors="replace")
        if st != n.OMNI_E_BUFFER_TOO_SMALL:
            return ""
        size = max(needed.value, size + 1)
    return ""


def _check(lib: ctypes.CDLL, status: int) -> None:
    if status != n.OMNI_OK:
        raise error_for(status, status_name(status), _last_error(lib))


def _u32(name: str, value: int) -> int:
    if isinstance(value, bool) or not isinstance(value, int) or not 0 <= value <= _U32_MAX:
        raise InvalidArgumentError(
            n.OMNI_E_INVALID_ARG, "OMNI_E_INVALID_ARG", f"{name} must be an int in 0..=2^32-1"
        )
    return value


class Engine:
    """A loaded scene with its simulation, camera, lights and last frame.

    Create with `Engine.load_path` or `Engine.load_json`. Release with
    `close()` or a ``with`` block; close is idempotent and every later call
    raises `EngineClosedError`. Use one thread at a time (the library handle
    is not thread-safe)."""

    __slots__ = ("_lib", "_handle")

    def __init__(self, *_: Any) -> None:
        raise TypeError("use Engine.load_path(...) or Engine.load_json(...)")

    @classmethod
    def _adopt(cls, lib: ctypes.CDLL, handle: c_void_p) -> Engine:
        self = object.__new__(cls)
        self._lib = lib
        self._handle = handle
        return self

    @classmethod
    def load_path(cls, path: str | os.PathLike[str]) -> Engine:
        """Load a scene file (v1 or v2; v2 `uses` asset libraries resolve
        relative to the file)."""
        raw = os.fspath(path)
        data = raw if isinstance(raw, bytes) else raw.encode("utf-8")
        if b"\0" in data:
            raise InvalidArgumentError(
                n.OMNI_E_INVALID_ARG, "OMNI_E_INVALID_ARG", "path contains a NUL byte"
            )
        lib = load_library()
        out = c_void_p()
        _check(lib, lib.omni_engine_load_scene_path(data, byref(out)))
        return cls._adopt(lib, out)

    @classmethod
    def load_json(cls, json: str | bytes) -> Engine:
        """Load a scene from JSON text (`uses` libraries are not resolved)."""
        data = json.encode("utf-8") if isinstance(json, str) else bytes(json)
        lib = load_library()
        out = c_void_p()
        _check(lib, lib.omni_engine_load_scene_json(data, len(data), byref(out)))
        return cls._adopt(lib, out)

    # -- lifetime ---------------------------------------------------------

    @property
    def closed(self) -> bool:
        return self._handle is None

    def close(self) -> None:
        """Destroy the library handle. Safe to call any number of times."""
        handle, self._handle = self._handle, None
        if handle is not None:
            self._lib.omni_engine_destroy(handle)

    def __enter__(self) -> Engine:
        self._h()
        return self

    def __exit__(self, *exc: object) -> None:
        self.close()

    def __del__(self) -> None:
        # Safety net only; callers are expected to close() explicitly.
        try:
            self.close()
        except Exception:  # noqa: BLE001 - never raise from a finalizer
            pass

    def __repr__(self) -> str:
        return f"<omni_ascii.Engine {'closed' if self.closed else 'open'}>"

    def _h(self) -> c_void_p:
        if self._handle is None:
            raise EngineClosedError()
        return self._handle

    def _call(self, fn_name: str, *args: Any) -> None:
        h = self._h()
        _check(self._lib, getattr(self._lib, fn_name)(h, *args))

    # -- simulation -------------------------------------------------------

    def step(self, steps: int = 1) -> None:
        """Advance the simulation by `steps` fixed ticks."""
        self._call("omni_engine_step", _u32("steps", steps))

    def tick(self) -> int:
        """Number of steps taken since load."""
        out = c_uint64()
        self._call("omni_engine_tick", byref(out))
        return out.value

    def set_input(self, object_id: int, x: float, y: float, z: float = 0.0) -> None:
        """Set the move direction of controlled entity `object_id` (applies
        from the next step). Object ids are entity indices in scene order."""
        self._call("omni_engine_set_input", _u32("object_id", object_id), x, y, z)

    # -- pose (ABI revision 1, ADR 0007) ----------------------------------

    def _r1(self, fn_name: str) -> None:
        if abi_revision() < 1 or not hasattr(self._lib, fn_name):
            raise UnimplementedError(
                n.OMNI_E_UNIMPLEMENTED, "OMNI_E_UNIMPLEMENTED", f"{fn_name} needs omni-ffi ABI revision 1"
            )

    def set_pose_target(self, object_id: int, x: float, y: float, z: float, yaw: float) -> None:
        """Target pose of driven entity `object_id`: it turns toward `yaw`
        (radians) and moves toward `(x, y, z)` (bottom centre of its box)
        from the next step, within its scene speed and turn-rate limits."""
        self._r1("omni_engine_set_pose_target")
        self._call("omni_engine_set_pose_target", _u32("object_id", object_id), x, y, z, yaw)

    def light_set_pos(self, index: int, x: float, y: float, z: float) -> None:
        """Move light `index` to world `(x, y, z)`; a light mounted on an
        entity follows that entity and raises InvalidArgumentError here."""
        self._r1("omni_engine_light_set_pos")
        self._call("omni_engine_light_set_pos", _u32("index", index), x, y, z)

    def entity_pose(self, object_id: int) -> tuple[float, float, float, float]:
        """`(x, y, z, yaw)` of any entity: bottom centre of its box, heading
        in radians."""
        self._r1("omni_engine_entity_pose")
        out = n.OmniPose()
        self._call("omni_engine_entity_pose", _u32("object_id", object_id), byref(out))
        return (out.x, out.y, out.z, out.yaw)

    # -- camera -----------------------------------------------------------

    def camera_pan(self, dx_cells: float, dy_cells: float) -> None:
        self._call("omni_engine_camera_pan", dx_cells, dy_cells)

    def camera_zoom(self, factor: float) -> None:
        self._call("omni_engine_camera_zoom", factor)

    def camera_reset(self) -> None:
        self._call("omni_engine_camera_reset")

    # -- lights -----------------------------------------------------------

    def light_count(self) -> int:
        out = c_uint32()
        self._call("omni_engine_light_count", byref(out))
        return out.value

    def light_set(self, index: int, enabled: bool, intensity: float) -> None:
        """Switch light `index` on or off and set its intensity."""
        self._call("omni_engine_light_set", _u32("index", index), 1 if enabled else 0, intensity)

    # -- frame ------------------------------------------------------------

    def render(self) -> None:
        """Render the current state into the engine's frame."""
        self._call("omni_engine_render")

    def frame_size(self) -> tuple[int, int]:
        """(width, height) of the frame grid in character cells."""
        w, h = c_uint16(), c_uint16()
        self._call("omni_engine_frame_size", byref(w), byref(h))
        return w.value, h.value

    def cells(self) -> ctypes.Array[n.OmniCell]:
        """Bulk copy of the last frame: a ctypes array of `OmniCell`,
        row-major, length width*height. Supports the buffer protocol
        (`bytes(arr)`, `memoryview(arr)`)."""
        w, h = self.frame_size()
        count = w * h
        written = c_size_t(0)
        buf = (n.OmniCell * count)()
        self._call("omni_engine_frame_read_cells", buf, count, byref(written))
        if written.value != count:
            raise OmniError(
                None, "SIZE_MISMATCH", f"library wrote {written.value} cells, frame is {w}x{h}"
            )
        return buf

    def cells_bytes(self) -> bytes:
        """`cells()` as raw 16-byte little-endian records (canonical dump)."""
        return bytes(self.cells())

    def text(self) -> str:
        """Last frame as text: every row followed by ``\\n`` (same bytes as Rust
        `CharacterFrame::to_text`)."""
        w, h = self.frame_size()
        size = w * h + h  # ASCII glyphs plus separators; retried if short
        for _ in range(2):
            buf = ctypes.create_string_buffer(max(size, 1))
            needed = c_size_t(0)
            st = self._lib.omni_engine_frame_read_text(self._h(), buf, size, byref(needed))
            if st == n.OMNI_E_BUFFER_TOO_SMALL and needed.value > size:
                size = needed.value
                continue
            _check(self._lib, st)
            return buf.raw[: needed.value].decode("utf-8")
        raise OmniError(None, "SIZE_MISMATCH", "text size changed between reads")
