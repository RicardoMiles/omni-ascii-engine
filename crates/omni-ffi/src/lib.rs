//! C ABI facade (ABI v1) over the same omni-core / omni-scene the Rust API
//! uses. The C++ wrapper (`bindings/cpp`) and the Python ctypes package
//! (`bindings/python`) call only these symbols; neither reimplements the
//! renderer. Contract: ADR 0006 and
//! `.kiro/specs/visual-quality-prototype/design.md` §8. The C header
//! `bindings/cpp/include/omni.h` mirrors this file and is the reference
//! for foreign callers.
//!
//! Rules every function follows:
//! - Returns an [`OmniStatus`]; `OMNI_OK` is 0. On failure the calling
//!   thread's last error message is set ([`omni_last_error_message`]); a
//!   success leaves it unchanged.
//! - Never unwinds into the caller: bodies run under `catch_unwind` and a
//!   caught panic returns `OMNI_E_PANIC` (the engine handle stays valid
//!   to destroy, nothing else is guaranteed).
//! - Null pointers are reported as `OMNI_E_NULL`, never dereferenced.
//! - Output buffers take an explicit capacity; `OMNI_E_BUFFER_TOO_SMALL`
//!   reports the required size through `needed`/`written` and writes
//!   nothing else. A null buffer with capacity 0 is a size query.
//! - Strings in are NUL-terminated UTF-8; text out is UTF-8 without NUL
//!   unless stated.
//! - An [`OmniEngine`] is owned by the caller from a successful load until
//!   [`omni_engine_destroy`]; it is not thread-safe (one thread at a time).
//!
//! Owner: integrator for the frozen symbol list and constants (T1); the
//! FFI worker (wt/ffi-cpp) implements the bodies.
// The FFI boundary needs raw pointers; each unsafe block states its contract.
#![allow(unsafe_code)]

use std::cell::RefCell;
use std::ffi::{c_char, CStr, CString};
use std::fmt::Display;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use omni_core::{
    render, Camera, Cell, CharacterFrame, CoreError, EntityPose, Input, LightId, ObjectId,
    SimConfig, Simulation, Vec3, World,
};
use omni_scene::{SceneDesc, SceneError};

/// ABI version returned by [`omni_abi_version`]. Bumped on any breaking
/// change to a symbol, struct layout or status meaning.
pub const OMNI_ABI_VERSION: u32 = 1;

/// Additive revision of ABI v1 returned by [`omni_abi_revision`] (ADR 0007).
/// Revision 1 adds [`omni_abi_revision`], [`OmniPose`],
/// [`omni_engine_set_pose_target`], [`omni_engine_entity_pose`] and
/// [`omni_engine_light_set_pos`]; no v1
/// symbol changes. Callers that need them check `omni_abi_revision() >= 1`.
pub const OMNI_ABI_REVISION: u32 = 1;

/// Entity pose (ABI revision 1): bottom centre of the collision box and
/// heading about +Z in radians (0 = asset +X along world +X). 16 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OmniPose {
    /// World X.
    pub x: f32,
    /// World Y.
    pub y: f32,
    /// World Z.
    pub z: f32,
    /// Heading, radians.
    pub yaw: f32,
}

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
/// The function is declared but not implemented yet. No v1 function
/// returns it any more; the value stays reserved.
pub const OMNI_E_UNIMPLEMENTED: OmniStatus = 99;

/// Opaque engine handle: one loaded scene, its simulation, camera and
/// last rendered frame. Only ever used through a pointer.
pub struct OmniEngine {
    sim: Simulation,
    camera: Camera,
    background: Cell,
    frame: CharacterFrame,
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

impl From<&Cell> for OmniCell {
    fn from(c: &Cell) -> Self {
        Self {
            glyph: c.glyph,
            fg: [c.fg.r, c.fg.g, c.fg.b],
            bg: [c.bg.r, c.bg.g, c.bg.b],
            reserved: 0,
            object: c.object.map_or(u32::MAX, |id| id.0),
            depth: c.depth,
        }
    }
}

// ---------------------------------------------------------------- errors

thread_local! {
    static LAST_ERROR: RefCell<CString> = RefCell::new(CString::default());
}

/// A failed call: status plus message for the thread's last error.
struct Failure(OmniStatus, String);

type Res = Result<(), Failure>;

fn fail<T>(status: OmniStatus, message: impl Display) -> Result<T, Failure> {
    Err(Failure(status, message.to_string()))
}

fn set_last_error(message: &str) {
    // Interior NULs cannot occur in our messages except through user text
    // (paths); replace them so the C string stays complete.
    let text = CString::new(message.replace('\0', "\u{FFFD}")).unwrap_or_default();
    LAST_ERROR.with(|e| *e.borrow_mut() = text);
}

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    let what = payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic payload".into());
    format!("panic in omni-ffi: {what}")
}

/// Runs `body` with panics caught; records the failure message.
fn guard(body: impl FnOnce() -> Res) -> OmniStatus {
    match catch_unwind(AssertUnwindSafe(body)) {
        Ok(Ok(())) => OMNI_OK,
        Ok(Err(Failure(status, message))) => {
            set_last_error(&message);
            status
        }
        Err(payload) => {
            set_last_error(&panic_message(payload.as_ref()));
            OMNI_E_PANIC
        }
    }
}

fn core_status(e: &CoreError) -> OmniStatus {
    match e {
        CoreError::UnknownObject(_) | CoreError::UnknownLight(_) => OMNI_E_NOT_FOUND,
        // NotDriven, NotControllable, NonFinite, ... (non_exhaustive enum).
        _ => OMNI_E_INVALID_ARG,
    }
}

fn scene_failure(e: &SceneError) -> Failure {
    let status = if matches!(e, SceneError::Io { .. }) {
        OMNI_E_IO
    } else {
        OMNI_E_SCENE
    };
    Failure(status, e.to_string())
}

// ----------------------------------------------------- pointer helpers

/// # Safety
/// `engine` must be null or a live handle.
unsafe fn engine_ref<'a>(engine: *const OmniEngine) -> Result<&'a OmniEngine, Failure> {
    // SAFETY: caller contract — null or a live, unaliased-for-writes handle.
    unsafe { engine.as_ref() }.map_or_else(|| fail(OMNI_E_NULL, "engine is null"), Ok)
}

/// # Safety
/// `engine` must be null or a live handle not used elsewhere during the call.
unsafe fn engine_mut<'a>(engine: *mut OmniEngine) -> Result<&'a mut OmniEngine, Failure> {
    // SAFETY: caller contract — null or a live handle used by one thread.
    unsafe { engine.as_mut() }.map_or_else(|| fail(OMNI_E_NULL, "engine is null"), Ok)
}

/// Writes `value` through `ptr` if it is not null.
///
/// # Safety
/// `ptr` must be null or valid and aligned for one `T` write.
unsafe fn write_opt<T>(ptr: *mut T, value: T) {
    if !ptr.is_null() {
        // SAFETY: caller contract.
        unsafe { ptr.write(value) };
    }
}

/// Copies `src` into the caller buffer `(buf, len)`, reporting `src.len()`
/// through `needed`. Null `buf` with `len == 0` is a size query.
///
/// # Safety
/// `buf` null or valid for `len` writes of `T`; `needed` null or valid.
unsafe fn copy_out<T: Copy>(src: &[T], buf: *mut T, len: usize, needed: *mut usize) -> Res {
    // SAFETY: caller contract on `needed`.
    unsafe { write_opt(needed, src.len()) };
    if len < src.len() {
        return fail(
            OMNI_E_BUFFER_TOO_SMALL,
            format!("buffer holds {len}, {} needed", src.len()),
        );
    }
    if buf.is_null() {
        return fail(OMNI_E_NULL, "output buffer is null");
    }
    // SAFETY: `buf` is valid for `len >= src.len()` writes (caller
    // contract) and cannot overlap engine-owned `src`.
    unsafe { std::ptr::copy_nonoverlapping(src.as_ptr(), buf, src.len()) };
    Ok(())
}

fn finite(field: &str, values: &[f32]) -> Res {
    if values.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        fail(OMNI_E_INVALID_ARG, format!("{field}: value is not finite"))
    }
}

// ----------------------------------------------------------- building

impl OmniEngine {
    /// Same steps as the Rust example `examples/render_scene.rs`: scene
    /// seed, start camera, scene frame size and background; then renders
    /// the start frame so a frame can be read before the first render.
    fn new(desc: &SceneDesc, world: World) -> Result<Self, Failure> {
        let scene_err = |what: &str, e: CoreError| Failure(OMNI_E_SCENE, format!("{what}: {e}"));
        let style = desc.background().map_err(|e| scene_failure(&e))?;
        let palette = world.palette();
        let background = Cell {
            glyph: style.glyph,
            fg: palette.get(style.fg).unwrap_or_default(),
            bg: palette.get(style.bg).unwrap_or_default(),
            depth: f32::INFINITY,
            object: None,
        };
        let camera = Camera::new(desc.camera_desc()).map_err(|e| scene_err("camera", e))?;
        let frame = CharacterFrame::new(desc.frame_size()).map_err(|e| scene_err("frame", e))?;
        let sim = Simulation::new(world, SimConfig { seed: desc.seed });
        let mut engine = Self {
            sim,
            camera,
            background,
            frame,
        };
        engine.render();
        Ok(engine)
    }

    fn render(&mut self) {
        render(
            self.sim.world(),
            &self.camera,
            self.background,
            &mut self.frame,
        );
    }
}

/// # Safety
/// `out` must be valid for one pointer write (checked non-null by caller).
unsafe fn hand_out(out: *mut *mut OmniEngine, engine: OmniEngine) {
    // SAFETY: caller contract.
    unsafe { out.write(Box::into_raw(Box::new(engine))) };
}

// ------------------------------------------------------------ symbols

/// ABI version of this library ([`OMNI_ABI_VERSION`]).
#[no_mangle]
pub extern "C" fn omni_abi_version() -> u32 {
    OMNI_ABI_VERSION
}

/// Additive revision of ABI v1 ([`OMNI_ABI_REVISION`]; revision 1).
#[no_mangle]
pub extern "C" fn omni_abi_revision() -> u32 {
    OMNI_ABI_REVISION
}

/// Sets the target pose of driven entity `object` (revision 1, ADR 0007):
/// from the next step it turns toward `yaw` and moves toward `(x, y, z)`
/// (bottom centre of its box) within its scene speed and turn-rate limits.
/// Unknown object: `OMNI_E_NOT_FOUND`; not driven or non-finite:
/// `OMNI_E_INVALID_ARG`.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_set_pose_target(
    engine: *mut OmniEngine,
    object: u32,
    x: f32,
    y: f32,
    z: f32,
    yaw: f32,
) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        let target = EntityPose {
            pos: Vec3::new(x, y, z),
            yaw,
        };
        e.sim
            .set_pose_target(ObjectId(object), target)
            .map_err(|err| Failure(core_status(&err), err.to_string()))
    })
}

/// Moves light `index` to world `(x, y, z)` (revision 1, ADR 0007); other
/// light fields keep their values. Unknown index: `OMNI_E_NOT_FOUND`;
/// non-finite, or the light is mounted on an entity (its position follows
/// the entity): `OMNI_E_INVALID_ARG`.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_light_set_pos(
    engine: *mut OmniEngine,
    index: u32,
    x: f32,
    y: f32,
    z: f32,
) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        let count = e.sim.world().lights().len();
        let found = usize::try_from(index)
            .ok()
            .and_then(|i| e.sim.world().lights().get(i).copied());
        let (Some(light), Ok(id)) = (found, u16::try_from(index)) else {
            return fail(
                OMNI_E_NOT_FOUND,
                format!("light {index} does not exist ({count} lights)"),
            );
        };
        if e.sim.world().light_mount(LightId(id)).is_some() {
            return fail(
                OMNI_E_INVALID_ARG,
                format!("light {index} is mounted on an entity; move the entity instead"),
            );
        }
        let light = omni_core::PointLight {
            pos: Vec3::new(x, y, z),
            ..light
        };
        e.sim
            .set_light(LightId(id), light)
            .map_err(|err| Failure(core_status(&err), err.to_string()))
    })
}

/// Writes the current pose of any entity `object` to `*out` (revision 1).
/// Unknown object: `OMNI_E_NOT_FOUND`.
///
/// # Safety
/// `engine` must be null or a live handle; `out` null or valid for a write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_entity_pose(
    engine: *const OmniEngine,
    object: u32,
    out: *mut OmniPose,
) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_ref(engine) }?;
        if out.is_null() {
            return fail(OMNI_E_NULL, "out is null");
        }
        let Some(p) = e.sim.entity_pose(ObjectId(object)) else {
            return fail(OMNI_E_NOT_FOUND, format!("object {object} does not exist"));
        };
        let pose = OmniPose {
            x: p.pos.x,
            y: p.pos.y,
            z: p.pos.z,
            yaw: p.yaw,
        };
        // SAFETY: non-null, valid for a write (caller contract).
        unsafe { out.write(pose) };
        Ok(())
    })
}

/// Static NUL-terminated name of `status` (e.g. `"OMNI_E_SCENE"`); never
/// null, `"OMNI_E_UNKNOWN"` for unknown codes. Must not be freed.
#[no_mangle]
pub extern "C" fn omni_status_name(status: OmniStatus) -> *const c_char {
    let name: &'static CStr = match status {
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
/// into `buf`. `needed` receives the byte count including the NUL. The
/// message is `""` before any failure. This function never changes the
/// stored message, also when it fails itself.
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
    let result = catch_unwind(AssertUnwindSafe(|| {
        LAST_ERROR.with(|e| {
            let msg = e.borrow();
            // SAFETY: forwarded caller contract on `buf`, `len`, `needed`.
            unsafe { copy_out(msg.as_bytes_with_nul(), buf.cast::<u8>(), len, needed) }
        })
    }));
    match result {
        Ok(Ok(())) => OMNI_OK,
        Ok(Err(Failure(status, _))) => status,
        Err(_) => OMNI_E_PANIC,
    }
}

/// Loads a scene file (v1 or v2, with its `uses` asset libraries) and
/// returns a new engine in `*out` (`*out` is set to null on failure).
///
/// # Safety
/// `path` must be null or a NUL-terminated string; `out` must be null or
/// valid for one pointer write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_load_scene_path(
    path: *const c_char,
    out: *mut *mut OmniEngine,
) -> OmniStatus {
    guard(|| {
        if out.is_null() {
            return fail(OMNI_E_NULL, "out is null");
        }
        // SAFETY: `out` is non-null and valid for a write (caller contract).
        unsafe { out.write(std::ptr::null_mut()) };
        if path.is_null() {
            return fail(OMNI_E_NULL, "path is null");
        }
        // SAFETY: `path` is a NUL-terminated string (caller contract).
        let path = unsafe { CStr::from_ptr(path) }
            .to_str()
            .or_else(|_| fail(OMNI_E_INVALID_ARG, "path is not valid UTF-8"))?;
        if path.is_empty() {
            return fail(OMNI_E_INVALID_ARG, "path is empty");
        }
        let loaded = omni_scene::load_path(Path::new(path)).map_err(|e| scene_failure(&e))?;
        let engine = OmniEngine::new(&loaded.desc, loaded.world)?;
        // SAFETY: checked non-null above.
        unsafe { hand_out(out, engine) };
        Ok(())
    })
}

/// Loads a scene from `len` bytes of UTF-8 JSON (`uses` libraries are not
/// resolved) and returns a new engine in `*out` (`*out` is set to null on
/// failure).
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
    guard(|| {
        if out.is_null() {
            return fail(OMNI_E_NULL, "out is null");
        }
        // SAFETY: `out` is non-null and valid for a write (caller contract).
        unsafe { out.write(std::ptr::null_mut()) };
        if json.is_null() {
            return fail(OMNI_E_NULL, "json is null");
        }
        // SAFETY: `json` is valid for `len` reads (caller contract).
        let bytes = unsafe { std::slice::from_raw_parts(json, len) };
        let text = std::str::from_utf8(bytes)
            .or_else(|e| fail(OMNI_E_INVALID_ARG, format!("json is not UTF-8: {e}")))?;
        let desc = omni_scene::load(text).map_err(|e| scene_failure(&e))?;
        let world = omni_scene::build_world(&desc).map_err(|e| scene_failure(&e))?;
        let engine = OmniEngine::new(&desc, world)?;
        // SAFETY: checked non-null above.
        unsafe { hand_out(out, engine) };
        Ok(())
    })
}

/// Destroys an engine. Null is a no-op. The handle must not be used after.
///
/// # Safety
/// `engine` must be null or a handle from a load function not yet destroyed.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_destroy(engine: *mut OmniEngine) {
    if engine.is_null() {
        return;
    }
    // A panic in a destructor must not unwind into C; the status is dropped
    // because this function returns nothing.
    let _ = guard(|| {
        // SAFETY: `engine` came from `Box::into_raw` in a load function and
        // is destroyed once (caller contract).
        drop(unsafe { Box::from_raw(engine) });
        Ok(())
    });
}

/// Advances the simulation by `steps` fixed ticks.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_step(engine: *mut OmniEngine, steps: u32) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        for _ in 0..steps {
            e.sim.step();
        }
        Ok(())
    })
}

/// Writes the number of steps taken to `*out`.
///
/// # Safety
/// `engine` must be null or a live handle; `out` null or valid for a write.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_tick(engine: *const OmniEngine, out: *mut u64) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_ref(engine) }?;
        if out.is_null() {
            return fail(OMNI_E_NULL, "out is null");
        }
        // SAFETY: non-null, valid for a write (caller contract).
        unsafe { out.write(e.sim.tick()) };
        Ok(())
    })
}

/// Sets the move input of controlled entity `object` (applies next step).
/// Unknown object: `OMNI_E_NOT_FOUND`; not controllable or non-finite:
/// `OMNI_E_INVALID_ARG`.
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
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        let input = Input {
            move_dir: Vec3::new(x, y, z),
        };
        e.sim
            .set_input(ObjectId(object), input)
            .map_err(|err| Failure(core_status(&err), err.to_string()))
    })
}

/// Pans the camera by whole or fractional character cells. Non-finite
/// deltas: `OMNI_E_INVALID_ARG`.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_camera_pan(
    engine: *mut OmniEngine,
    dx_cells: f32,
    dy_cells: f32,
) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        finite("camera pan", &[dx_cells, dy_cells])?;
        e.camera.pan(dx_cells, dy_cells);
        Ok(())
    })
}

/// Multiplies the camera zoom by `factor` (clamped to the core limits).
/// Non-finite or non-positive factor: `OMNI_E_INVALID_ARG`.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_camera_zoom(
    engine: *mut OmniEngine,
    factor: f32,
) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        finite("camera zoom", &[factor])?;
        if factor <= 0.0 {
            return fail(OMNI_E_INVALID_ARG, "camera zoom: factor must be > 0");
        }
        e.camera.zoom(factor);
        Ok(())
    })
}

/// Resets the camera to the scene's start camera.
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_camera_reset(engine: *mut OmniEngine) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        e.camera.reset();
        Ok(())
    })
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
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_ref(engine) }?;
        if out.is_null() {
            return fail(OMNI_E_NULL, "out is null");
        }
        let count = u32::try_from(e.sim.world().lights().len()).unwrap_or(u32::MAX);
        // SAFETY: non-null, valid for a write (caller contract).
        unsafe { out.write(count) };
        Ok(())
    })
}

/// Switches light `index` on (`enabled != 0`) or off and sets its intensity
/// (0..=16). Other light fields keep their scene values. Unknown index:
/// `OMNI_E_NOT_FOUND`; bad intensity: `OMNI_E_INVALID_ARG`.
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
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        let count = e.sim.world().lights().len();
        let found = usize::try_from(index)
            .ok()
            .and_then(|i| e.sim.world().lights().get(i).copied());
        let (Some(light), Ok(id)) = (found, u16::try_from(index)) else {
            return fail(
                OMNI_E_NOT_FOUND,
                format!("light {index} does not exist ({count} lights)"),
            );
        };
        let light = omni_core::PointLight {
            enabled: enabled != 0,
            intensity,
            ..light
        };
        e.sim
            .set_light(LightId(id), light)
            .map_err(|err| Failure(core_status(&err), err.to_string()))
    })
}

/// Renders the current state into the engine's frame. (A load also renders
/// the start frame.)
///
/// # Safety
/// `engine` must be null or a live handle.
#[no_mangle]
pub unsafe extern "C" fn omni_engine_render(engine: *mut OmniEngine) -> OmniStatus {
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_mut(engine) }?;
        e.render();
        Ok(())
    })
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
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_ref(engine) }?;
        if width.is_null() || height.is_null() {
            return fail(OMNI_E_NULL, "width or height is null");
        }
        let size = e.frame.size();
        // SAFETY: both non-null, valid for a write (caller contract).
        unsafe {
            width.write(size.width);
            height.write(size.height);
        }
        Ok(())
    })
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
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_ref(engine) }?;
        let cells: Vec<OmniCell> = e.frame.cells().iter().map(OmniCell::from).collect();
        // SAFETY: forwarded caller contract on `out`, `len`, `written`.
        unsafe { copy_out(&cells, out, len, written) }
    })
}

/// Copies the last rendered frame as text (every row followed by `\n`, so
/// `width * height + height` bytes; same bytes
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
    guard(|| {
        // SAFETY: caller contract.
        let e = unsafe { engine_ref(engine) }?;
        let text = e.frame.to_text();
        // SAFETY: forwarded caller contract on `buf`, `len`, `needed`.
        unsafe { copy_out(text.as_bytes(), buf, len, needed) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_and_cell_layout_are_frozen() {
        assert_eq!(omni_abi_version(), 1);
        assert_eq!(std::mem::size_of::<OmniCell>(), 16);
        assert_eq!(std::mem::align_of::<OmniCell>(), 4);
        assert_eq!(std::mem::offset_of!(OmniCell, glyph), 0);
        assert_eq!(std::mem::offset_of!(OmniCell, fg), 1);
        assert_eq!(std::mem::offset_of!(OmniCell, bg), 4);
        assert_eq!(std::mem::offset_of!(OmniCell, reserved), 7);
        assert_eq!(std::mem::offset_of!(OmniCell, object), 8);
        assert_eq!(std::mem::offset_of!(OmniCell, depth), 12);
    }

    #[test]
    fn status_names_are_static_c_strings() {
        // SAFETY: omni_status_name always returns a 'static NUL-terminated string.
        let name = |s| unsafe { CStr::from_ptr(omni_status_name(s)) };
        assert_eq!(name(OMNI_OK).to_str(), Ok("OMNI_OK"));
        assert_eq!(name(12345).to_str(), Ok("OMNI_E_UNKNOWN"));
    }

    #[test]
    fn guard_turns_a_panic_into_status_and_message() {
        let status = guard(|| panic!("boom"));
        assert_eq!(status, OMNI_E_PANIC);
        let msg = LAST_ERROR.with(|e| e.borrow().to_str().map(str::to_owned));
        assert_eq!(msg.as_deref(), Ok("panic in omni-ffi: boom"));
    }
}
