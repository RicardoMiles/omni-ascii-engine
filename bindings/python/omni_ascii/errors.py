"""Python exceptions for omni-ffi status codes."""

from __future__ import annotations

from . import _native as n


class OmniError(Exception):
    """A non-OK status from the engine library.

    `status` is the integer code, `status_name` its ABI name (e.g.
    ``"OMNI_E_SCENE"``) and `message` the library's last-error text for the
    failed call (may be empty)."""

    def __init__(self, status: int | None, status_name: str, message: str):
        self.status = status
        self.status_name = status_name
        self.message = message
        super().__init__(f"{status_name}: {message}" if message else status_name)


class NullPointerError(OmniError):
    """OMNI_E_NULL: the library saw a null pointer (a binding bug)."""


class InvalidArgumentError(OmniError, ValueError):
    """OMNI_E_INVALID_ARG, or an argument rejected before the call."""


class SceneError(OmniError):
    """OMNI_E_SCENE: the scene failed to parse, validate or build."""


class OmniIOError(OmniError, OSError):
    """OMNI_E_IO: a scene file could not be read."""


class BufferTooSmallError(OmniError):
    """OMNI_E_BUFFER_TOO_SMALL (the wrapper retries; seeing this is a bug)."""


class NotFoundError(OmniError, LookupError):
    """OMNI_E_NOT_FOUND: no such object or light index."""


class PanicError(OmniError):
    """OMNI_E_PANIC: a Rust panic was caught at the boundary. Only close()
    is still guaranteed to work on the engine."""


class UnimplementedError(OmniError, NotImplementedError):
    """OMNI_E_UNIMPLEMENTED: the library build has only the ABI skeleton."""


class EngineClosedError(OmniError, ValueError):
    """The Engine was used after close(); raised without calling the library."""

    def __init__(self) -> None:
        super().__init__(None, "ENGINE_CLOSED", "engine is closed")


_BY_STATUS: dict[int, type[OmniError]] = {
    n.OMNI_E_NULL: NullPointerError,
    n.OMNI_E_INVALID_ARG: InvalidArgumentError,
    n.OMNI_E_SCENE: SceneError,
    n.OMNI_E_IO: OmniIOError,
    n.OMNI_E_BUFFER_TOO_SMALL: BufferTooSmallError,
    n.OMNI_E_NOT_FOUND: NotFoundError,
    n.OMNI_E_PANIC: PanicError,
    n.OMNI_E_UNIMPLEMENTED: UnimplementedError,
}


def error_for(status: int, status_name: str, message: str) -> OmniError:
    """Exception instance for a non-OK `status` (unknown codes -> OmniError)."""
    return _BY_STATUS.get(status, OmniError)(status, status_name, message)
