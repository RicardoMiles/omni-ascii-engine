"""Python bindings for the Omni ASCII Engine.

A ctypes wrapper over the omni-ffi C ABI v1 shared library: the same Rust
core, scene loader and renderer the Rust and C++ APIs use. Python never
renders or simulates anything itself.

    from omni_ascii import Engine
    with Engine.load_path("assets/scenes/spatial-test.json") as eng:
        eng.step(60)
        eng.render()
        print(eng.text())
"""

from ._native import (
    ABI_REVISION,
    ABI_VERSION,
    CELL_OFFSETS,
    LIB_ENV,
    NO_OBJECT,
    SYMBOLS,
    OmniCell,
    OmniPose,
)
from ._native import AbiMismatchError, LibraryNotFoundError
from .engine import Engine, abi_revision, abi_version, library_path, load_library, status_name
from .errors import (
    BufferTooSmallError,
    EngineClosedError,
    InvalidArgumentError,
    NotFoundError,
    NullPointerError,
    OmniError,
    OmniIOError,
    PanicError,
    SceneError,
    UnimplementedError,
)

__all__ = [
    "ABI_REVISION",
    "ABI_VERSION",
    "CELL_OFFSETS",
    "LIB_ENV",
    "NO_OBJECT",
    "SYMBOLS",
    "AbiMismatchError",
    "BufferTooSmallError",
    "Engine",
    "EngineClosedError",
    "InvalidArgumentError",
    "LibraryNotFoundError",
    "NotFoundError",
    "NullPointerError",
    "OmniCell",
    "OmniPose",
    "OmniError",
    "OmniIOError",
    "PanicError",
    "SceneError",
    "UnimplementedError",
    "abi_revision",
    "abi_version",
    "library_path",
    "load_library",
    "status_name",
]

__version__ = "0.1.0"
