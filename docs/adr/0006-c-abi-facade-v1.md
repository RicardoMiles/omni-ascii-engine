# ADR 0006 — C ABI facade v1 for C++ and Python

Status: accepted (2026-12-03, engine-delivery D1). Supersedes the status of
ADR 0004 ("design only, nothing implemented tonight"): C++ and Python
bindings are now in scope (engine-delivery F4–F6). ADR 0004 stays as history.

## Context
F4/F5 require usable C++ and Python bindings over the same Rust core and
scene, with failure handling and explicit resource release; F6 requires the
same scene/seed/input/steps to give the same frame in all three languages.
ADR 0004 proposed separate world/sim/camera/frame handles. Binding internal
structs would freeze the visual representation that round 2 is still building.

## Decision
- New crate `crates/omni-ffi` (cdylib + staticlib + rlib) exports a small
  facade over one opaque `OmniEngine` handle = loaded scene + simulation +
  camera + last frame. No internal struct crosses the boundary except the
  plain `OmniCell` (16 bytes, `repr(C)`).
- Symbols (ABI v1): `omni_abi_version`, `omni_status_name`,
  `omni_last_error_message`, `omni_engine_load_scene_path`,
  `omni_engine_load_scene_json`, `omni_engine_destroy`, `omni_engine_step`,
  `omni_engine_tick`, `omni_engine_set_input`, `omni_engine_camera_pan`,
  `omni_engine_camera_zoom`, `omni_engine_camera_reset`,
  `omni_engine_light_count`, `omni_engine_light_set`, `omni_engine_render`,
  `omni_engine_frame_size`, `omni_engine_frame_read_cells`,
  `omni_engine_frame_read_text`.
- Errors: `int32` status codes (0 = OK, stable values in `omni-ffi/src/lib.rs`)
  plus a thread-local UTF-8 last-error message. Buffers take explicit
  capacities; too-small buffers report the needed size and write nothing.
- Panics: every body runs under `catch_unwind`; a caught panic returns
  `OMNI_E_PANIC`. Nothing unwinds into C/C++. Null pointers are errors.
- Ownership: the caller owns an engine from successful load until
  `omni_engine_destroy` (null-safe). Not thread-safe per handle.
- C++ (`bindings/cpp`): header + move-only RAII `omni::Engine`, exceptions
  carrying status + message. Python (`bindings/python`): ctypes over the
  same shared library, `Engine` context manager closing exactly once,
  exceptions from status + message. Neither reimplements rendering.

## Alternatives
- cbindgen-generated header: fine later; a hand-written header for ~18
  symbols avoids a new build dependency now.
- PyO3/maturin: a second compiled extension and toolchain; ctypes reuses the
  C ABI the C++ path already proves. Revisit only with a documented reason.
- Separate world/sim/camera/frame handles (ADR 0004): more lifetime rules
  for callers; can be added in ABI v2 if needed.

## Cost
One more crate and a boundary that must stay in sync with the header.
Unsafe code is confined to `omni-ffi` (workspace keeps `unsafe_code = deny`;
the crate opts in with documented `# Safety` contracts).

## Verification
Rust unit tests on the facade (null/invalid/too-small/destroy), a real C++
example and tests run against the built library, a real Python example
and tests, and a Rust/C++/Python frame-text comparison on the same scene,
seed, input and steps (F6).
