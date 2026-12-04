"""ctypes declarations for the omni-ffi C ABI v1 (ADR 0006).

This module only finds the shared library and declares every v1 symbol with
its exact argument and return types. It holds no engine logic: rendering,
simulation and scene loading all run in the Rust library.
"""

from __future__ import annotations

import ctypes
import os
import sys
from ctypes import (
    POINTER,
    Structure,
    c_char_p,
    c_float,
    c_int32,
    c_size_t,
    c_uint8,
    c_uint16,
    c_uint32,
    c_uint64,
    c_void_p,
)
from pathlib import Path

#: ABI version this package was written for (`OMNI_ABI_VERSION`).
ABI_VERSION = 1

#: Environment variable naming the shared library file to load.
LIB_ENV = "OMNI_FFI_LIB"

# Status codes, values frozen in crates/omni-ffi/src/lib.rs.
OMNI_OK = 0
OMNI_E_NULL = 1
OMNI_E_INVALID_ARG = 2
OMNI_E_SCENE = 3
OMNI_E_IO = 4
OMNI_E_BUFFER_TOO_SMALL = 5
OMNI_E_NOT_FOUND = 6
OMNI_E_PANIC = 7
OMNI_E_UNIMPLEMENTED = 99


class OmniCell(Structure):
    """One character cell, layout identical to the Rust `OmniCell` (16 bytes)."""

    _fields_ = [
        ("glyph", c_uint8),
        ("fg", c_uint8 * 3),
        ("bg", c_uint8 * 3),
        ("reserved", c_uint8),
        ("object", c_uint32),
        ("depth", c_float),
    ]


#: Field byte offsets of the Rust `#[repr(C)] OmniCell`.
CELL_OFFSETS = {"glyph": 0, "fg": 1, "bg": 4, "reserved": 7, "object": 8, "depth": 12}

if (
    ctypes.sizeof(OmniCell) != 16
    or ctypes.alignment(OmniCell) != 4
    or any(getattr(OmniCell, f).offset != o for f, o in CELL_OFFSETS.items())
):
    raise ImportError("ctypes OmniCell layout differs from the ABI v1 layout")

#: `object` value of a cell that shows no object (`u32::MAX`).
NO_OBJECT = 0xFFFF_FFFF

_EnginePtr = c_void_p
_Status = c_int32

# name -> (restype, argtypes); the full v1 symbol list, nothing more.
_SIGNATURES = {
    "omni_abi_version": (c_uint32, []),
    "omni_status_name": (c_char_p, [_Status]),
    "omni_last_error_message": (_Status, [c_char_p, c_size_t, POINTER(c_size_t)]),
    "omni_engine_load_scene_path": (_Status, [c_char_p, POINTER(_EnginePtr)]),
    "omni_engine_load_scene_json": (_Status, [c_char_p, c_size_t, POINTER(_EnginePtr)]),
    "omni_engine_destroy": (None, [_EnginePtr]),
    "omni_engine_step": (_Status, [_EnginePtr, c_uint32]),
    "omni_engine_tick": (_Status, [_EnginePtr, POINTER(c_uint64)]),
    "omni_engine_set_input": (_Status, [_EnginePtr, c_uint32, c_float, c_float, c_float]),
    "omni_engine_camera_pan": (_Status, [_EnginePtr, c_float, c_float]),
    "omni_engine_camera_zoom": (_Status, [_EnginePtr, c_float]),
    "omni_engine_camera_reset": (_Status, [_EnginePtr]),
    "omni_engine_light_count": (_Status, [_EnginePtr, POINTER(c_uint32)]),
    "omni_engine_light_set": (_Status, [_EnginePtr, c_uint32, c_uint8, c_float]),
    "omni_engine_render": (_Status, [_EnginePtr]),
    "omni_engine_frame_size": (_Status, [_EnginePtr, POINTER(c_uint16), POINTER(c_uint16)]),
    "omni_engine_frame_read_cells": (
        _Status,
        [_EnginePtr, POINTER(OmniCell), c_size_t, POINTER(c_size_t)],
    ),
    "omni_engine_frame_read_text": (
        _Status,
        [_EnginePtr, c_char_p, c_size_t, POINTER(c_size_t)],
    ),
}

SYMBOLS = tuple(_SIGNATURES)


class OmniPose(Structure):
    """Entity pose (ABI v1 revision 1, ADR 0007): bottom centre of the
    collision box and heading in radians; 16 bytes."""

    _fields_ = [("x", c_float), ("y", c_float), ("z", c_float), ("yaw", c_float)]


#: Additive ABI v1 revision this package can use (`OMNI_ABI_REVISION`).
ABI_REVISION = 1

# Revision-1 symbols (ADR 0007). Declared when the library has them; an
# older v1 library still loads, and the calls then raise UnimplementedError.
_SIGNATURES_R1 = {
    "omni_abi_revision": (c_uint32, []),
    "omni_engine_set_pose_target": (
        _Status,
        [_EnginePtr, c_uint32, c_float, c_float, c_float, c_float],
    ),
    "omni_engine_entity_pose": (_Status, [_EnginePtr, c_uint32, POINTER(OmniPose)]),
    "omni_engine_light_set_pos": (_Status, [_EnginePtr, c_uint32, c_float, c_float, c_float]),
}

SYMBOLS_R1 = tuple(_SIGNATURES_R1)


def _lib_file_name() -> str:
    if sys.platform == "darwin":
        return "libomni_ffi.dylib"
    if sys.platform == "win32":
        return "omni_ffi.dll"
    return "libomni_ffi.so"


def default_library_candidates() -> list[Path]:
    """Places searched when `OMNI_FFI_LIB` is unset: `$CARGO_TARGET_DIR/release`
    first when that variable is set (the build Cargo actually wrote), then
    `target/release` of the nearest enclosing directory that has one (the repo
    or worktree root)."""
    name = _lib_file_name()
    here = Path(__file__).resolve().parent
    found = [p / "target" / "release" / name for p in here.parents]
    target_dir = os.environ.get("CARGO_TARGET_DIR")
    if target_dir:
        found.insert(0, Path(target_dir).resolve() / "release" / name)
    return found


class LibraryNotFoundError(OSError):
    """The omni-ffi shared library could not be found or opened."""


class AbiMismatchError(ImportError):
    """The loaded library reports a different ABI version than this package."""


def find_library(path: str | os.PathLike[str] | None = None) -> Path:
    """Resolve the library file: explicit `path`, then `$OMNI_FFI_LIB`, then
    the first existing default candidate."""
    if path is None:
        path = os.environ.get(LIB_ENV) or None
    if path is not None:
        p = Path(path)
        if not p.is_file():
            raise LibraryNotFoundError(f"omni-ffi library not found: {p}")
        return p
    for p in default_library_candidates():
        if p.is_file():
            return p
    raise LibraryNotFoundError(
        f"omni-ffi library {_lib_file_name()} not found under any target/release "
        f"above {Path(__file__).resolve().parent}; build it with "
        f"`cargo build -p omni-ffi --release` or set {LIB_ENV}"
    )


def open_library(path: str | os.PathLike[str] | None = None) -> ctypes.CDLL:
    """Open the library, declare all v1 symbols and check the ABI version."""
    file = find_library(path)
    try:
        lib = ctypes.CDLL(str(file))
    except OSError as e:
        raise LibraryNotFoundError(f"cannot open {file}: {e}") from e
    for name, (restype, argtypes) in _SIGNATURES.items():
        try:
            fn = getattr(lib, name)
        except AttributeError as e:
            raise AbiMismatchError(f"{file} lacks ABI v1 symbol {name}") from e
        fn.restype = restype
        fn.argtypes = argtypes
    for name, (restype, argtypes) in _SIGNATURES_R1.items():
        fn = getattr(lib, name, None)
        if fn is not None:
            fn.restype = restype
            fn.argtypes = argtypes
    found = lib.omni_abi_version()
    if found != ABI_VERSION:
        raise AbiMismatchError(
            f"{file} has ABI version {found}; this package needs {ABI_VERSION}"
        )
    lib._omni_path = file  # type: ignore[attr-defined]
    return lib
