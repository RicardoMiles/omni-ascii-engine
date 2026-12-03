//! C ABI facade (ABI v1) over the same omni-core / omni-scene the Rust API
//! uses. The C++ wrapper (`bindings/cpp`) and the Python ctypes package
//! (`bindings/python`) call only these symbols; neither reimplements the
//! renderer. Contract: ADR 0006 and
//! `.kiro/specs/visual-quality-prototype/design.md` §8.
//!
//! Rules every function follows:
//! - Returns an [`OmniStatus`]; `OMNI_OK` is 0. On failure the calling
//!   thread's last error message is set ([`omni_last_error_message`]).
//! - Never unwinds into the caller: bodies run under `catch_unwind` and a
//!   caught panic returns `OMNI_E_PANIC` (the engine handle stays valid
//!   to destroy, nothing else is guaranteed).
//! - Null pointers are reported as `OMNI_E_NULL`, never dereferenced.
//! - Output buffers take an explicit capacity; `OMNI_E_BUFFER_TOO_SMALL`
//!   reports the required size through `needed`/`written` and writes
//!   nothing else.
//! - Strings in are NUL-terminated UTF-8; text out is UTF-8 without NUL
//!   unless stated.
//! - An [`OmniEngine`] is owned by the caller from a successful load until
//!   [`omni_engine_destroy`]; it is not thread-safe (one thread at a time).
//!
//! Owner: integrator for the frozen symbol list and constants (T1); the
//! FFI worker (wt/ffi-cpp) implements the bodies, which return
//! `OMNI_E_UNIMPLEMENTED` until then.
// The FFI boundary needs raw pointers; each unsafe block states its contract.
#![allow(unsafe_code)]

use std::ffi::c_char;

/// ABI version returned by [`omni_abi_version`]. Bumped on any breaking
/// change to a symbol, struct layout or status meaning.
pub const OMNI_ABI_VERSION: u32 = 1;

/// Status code returned by every fallible function.
pub type OmniStatus = i32;
/// Success.
pub const OMNI_OK: OmniStatus = 0;
/// A required pointer argument was null.
pub const OMNI_E_NULL: OmniStatus = 1;
/// An argument value was invalid (non-finite, out of range, bad UTF-8).
pub const OMNI_E_INVALID_ARG: OmniStatus = 2;
/// The scene failed to parse, validate or build.
pub const OMNI_E_SCENE: OmniStatus = 3;
/// A file could not be read.
pub const OMNI_E_IO: OmniStatus = 4;
/// An output buffer was too small; the required size was reported.
pub const OMNI_E_BUFFER_TOO_SMALL: OmniStatus = 5;
/// An object or light index does not exist.
pub const OMNI_E_NOT_FOUND: OmniStatus = 6;
/// A Rust panic was caught at the boundary.
pub const OMNI_E_PANIC: OmniStatus = 7;
/// The function is declared but not implemented yet.
pub const OMNI_E_UNIMPLEMENTED: OmniStatus = 99;

/// Opaque engine handle: one loaded scene, its simulation, camera and
/// last rendered frame. Only ever used through a pointer.
pub struct OmniEngine {
    _private: (),
}

/// One character cell as read by [`omni_engine_frame_read_cells`]
/// (16 bytes, C layout).
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OmniCell {
    /// Printable ASCII glyph (space = empty).
    pub glyph: u8,
    /// Foreground red, green, blue.
    pub fg: [u8; 3],
    /// Background red, green, blue.
    pub bg: [u8; 3],
    /// Reserved, always 0.
    pub reserved: u8,
    /// Object id shown, or `u32::MAX` for none.
    pub object: u32,
    /// Depth along camera forward; `+inf` for empty cells.
    pub depth: f32,
}

/// ABI version of this library ([`OMNI_ABI_VERSION`]).
#[no_mangle]
pub extern "C" fn omni_abi_version() -> u32 {
    OMNI_ABI_VERSION
}

/// Static NUL-terminated name of `status` (e.g. `"OMNI_E_SCENE"`); never
/// null, `"OMNI_E_UNKNOWN"` for unknown codes. Must not be freed.
#[no_mangle]
pub extern "C" fn omni_status_name(status: OmniStatus) -> *const c_char {
    let name: &'static std::ffi::CStr = match status {
        OMNI_OK => c"OMNI_OK",
        OMNI_E_NULL => c"OMNI_E_NULL",
        OMNI_E_INVALID_ARG => c"OMNI_E_INVALID_ARG",
        OMNI_E_SCENE => c"OMNI_E_SCENE",
        OMNI_E_IO => c"OMNI_E_IO",
        OMNI_E_BUFFER_TOO_SMALL => c"OMNI_E_BUFFER_TOO_SMALL",
        OMNI_E_NOT_FOUND => c"OMNI_E_NOT_FOUND",
        OMNI_E_PANIC => c"OMNI_E_PANIC",
        OMNI_E_UNIMPLEMENTED => c"OMNI_E_UNIMPLEMENTED",
        _ => c"OMNI_E_UNKNOWN",
    };
    name.as_ptr()
}

/// Copies the calling thread's last error message (UTF-8, NUL-terminated)
/// into `buf`. `needed` receives the byte count including the NUL.
///
/// # Safety
/// `buf` must be null or valid for `len` writable bytes; `needed` must be
/// null or valid for one `usize` write.
#[no_mangle]
pub unsafe extern "C" fn omni_last_error_message(
    buf: *mut c_char,
    len: usize,
    needed: *mut usize,
) -> OmniStatus {
    let _ = (buf, len, needed);
    OMNI_E_UNIMPLEMENTED
}

/// Loads a scene file (v1 or v2, with its `uses` asset libraries) and
/// returns a new engine in `*out`.
///
/// # Safety
/// `path` must be null or a NUL-terminated string; `out` must be null or
/// valid for one pointer write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_load_scene_path(
    path: *const c_char,
    out: *mut *mut OmniEngine,
) -> OmniStatus {
    let _ = (path, out);
    OMNI_E_UNIMPLEMENTED
}

/// Loads a scene from `len` bytes of UTF-8 JSON (`uses` libraries are not
/// resolved) and returns a new engine in `*out`.
///
/// # Safety
/// `json` must be null or valid for `len` readable bytes; `out` must be
/// null or valid for one pointer write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_load_scene_json(
    json: *const u8,
    len: usize,
    out: *mut *mut OmniEngine,
) -> OmniStatus {
    let _ = (json, len, out);
    OMNI_E_UNIMPLEMENTED
}

/// Destroys an engine. Null is a no-op. The handle must not be used after.
///
/// # Safety
/// `engine` must be null or a handle from a load function not yet destroyed.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_destroy(engine: *mut OmniEngine) {
    let _ = engine;
}

/// Advances the simulation by `steps` fixed ticks.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_step(engine: *mut OmniEngine, steps: u32) -> OmniStatus {
    let _ = (engine, steps);
    OMNI_E_UNIMPLEMENTED
}

/// Writes the number of steps taken to `*out`.
///
/// # Safety
/// `engine` must be null or a live handle; `out` null or valid for a write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_tick(engine: *const OmniEngine, out: *mut u64) -> OmniStatus {
    let _ = (engine, out);
    OMNI_E_UNIMPLEMENTED
}

/// Sets the move input of controlled entity `object` (applies next step).
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_set_input(
    engine: *mut OmniEngine,
    object: u32,
    x: f32,
    y: f32,
    z: f32,
) -> OmniStatus {
    let _ = (engine, object, x, y, z);
    OMNI_E_UNIMPLEMENTED
}

/// Pans the camera by whole or fractional character cells.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_camera_pan(
    engine: *mut OmniEngine,
    dx_cells: f32,
    dy_cells: f32,
) -> OmniStatus {
    let _ = (engine, dx_cells, dy_cells);
    OMNI_E_UNIMPLEMENTED
}

/// Multiplies the camera zoom by `factor` (clamped to the core limits).
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_camera_zoom(
    engine: *mut OmniEngine,
    factor: f32,
) -> OmniStatus {
    let _ = (engine, factor);
    OMNI_E_UNIMPLEMENTED
}

/// Resets the camera to the scene's start camera.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_camera_reset(engine: *mut OmniEngine) -> OmniStatus {
    let _ = engine;
    OMNI_E_UNIMPLEMENTED
}

/// Writes the number of point lights to `*out`.
///
/// # Safety
/// `engine` must be null or a live handle; `out` null or valid for a write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_light_count(
    engine: *const OmniEngine,
    out: *mut u32,
) -> OmniStatus {
    let _ = (engine, out);
    OMNI_E_UNIMPLEMENTED
}

/// Switches light `index` on (`enabled != 0`) or off and sets its intensity.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_light_set(
    engine: *mut OmniEngine,
    index: u32,
    enabled: u8,
    intensity: f32,
) -> OmniStatus {
    let _ = (engine, index, enabled, intensity);
    OMNI_E_UNIMPLEMENTED
}

/// Renders the current state into the engine's frame.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_render(engine: *mut OmniEngine) -> OmniStatus {
    let _ = engine;
    OMNI_E_UNIMPLEMENTED
}

/// Writes the frame grid size.
///
/// # Safety
/// `engine` must be null or a live handle; `width`/`height` null or valid
/// for a write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_frame_size(
    engine: *const OmniEngine,
    width: *mut u16,
    height: *mut u16,
) -> OmniStatus {
    let _ = (engine, width, height);
    OMNI_E_UNIMPLEMENTED
}

/// Copies the last rendered frame, row-major, into `out` (capacity `len`
/// cells). `written` receives `width * height` (also on
/// `OMNI_E_BUFFER_TOO_SMALL`).
///
/// # Safety
/// `engine` null or live; `out` null or valid for `len` [`OmniCell`]
/// writes; `written` null or valid for a write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_frame_read_cells(
    engine: *const OmniEngine,
    out: *mut OmniCell,
    len: usize,
    written: *mut usize,
) -> OmniStatus {
    let _ = (engine, out, len, written);
    OMNI_E_UNIMPLEMENTED
}

/// Copies the last rendered frame as text (rows joined by `\n`, same bytes
/// as `CharacterFrame::to_text`, no NUL) into `buf` (capacity `len`).
/// `needed` receives the byte count.
///
/// # Safety
/// `engine` null or live; `buf` null or valid for `len` writes; `needed`
/// null or valid for a write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_frame_read_text(
    engine: *const OmniEngine,
    buf: *mut u8,
    len: usize,
    needed: *mut usize,
) -> OmniStatus {
    let _ = (engine, buf, len, needed);
    OMNI_E_UNIMPLEMENTED
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_and_cell_layout_are_frozen() {
        assert_eq!(omni_abi_version(), 1);
        assert_eq!(std::mem::size_of::<OmniCell>(), 16);
        assert_eq!(std::mem::align_of::<OmniCell>(), 4);
    }

    #[test]
    fn status_names_are_static_c_strings() {
        // SAFETY: omni_status_name always returns a 'static NUL-terminated string.
        let name = |s| unsafe { std::ffi::CStr::from_ptr(omni_status_name(s)) };
        assert_eq!(name(OMNI_OK).to_str(), Ok("OMNI_OK"));
        assert_eq!(name(12345).to_str(), Ok("OMNI_E_UNKNOWN"));
    }
}
