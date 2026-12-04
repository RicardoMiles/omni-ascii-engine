# C / C++ binding (C ABI v1)

The C++ binding calls the same Rust core as the Rust API, through the C ABI
exported by `crates/omni-ffi` (library `omni_ffi`). It does not contain a
renderer. Contract: `docs/adr/0006-c-abi-facade-v1.md`.

| File | Role |
|---|---|
| `include/omni.h` | C header, the single source of truth for every foreign caller (C++, Python ctypes). `OMNI_ABI_VERSION` macro. |
| `include/omni.hpp` | C++17 header-only RAII wrapper: `omni::Engine`, `omni::Frame`, `omni::Error`. |
| `examples/scene_example.cpp` | Runs the shared binding scenario (same stages as the Python example): input + steps, light 0 off/on, pan, zoom, reset, an unknown-id error, explicit release. Writes every frame as `.txt`, `.size` and raw `.cells`. |
| `tests/test_omni.cpp` | ABI version, `OmniCell` layout, errors, too-small buffers, move semantics, destruction, determinism, panic containment. |
| `tests/c_smoke.c` | The header compiled as C11: load, step, render, read text, destroy. |
| `build.sh` | Builds the library (release), the C++ programs with `clang++` and the C smoke test with `clang`, runs both tests. |
| `parity.sh` | Runs the scenario through the Rust API (`crates/omni-ffi/tests/ffi_parity.rs`) and the C++ example and byte-compares text, size and every cell. |
| `run_evidence.sh` | Rebuilds everything and regenerates `docs/reports/engine-delivery/ffi-cpp/` (also runs the Python example on the same library). |

## Build and run

From the repository root (macOS, Rust from `rust-toolchain.toml`, Apple clang):

```sh
bindings/cpp/build.sh
mkdir -p /tmp/omni-frames
target/cpp/scene_example assets/scenes/spatial-test.json /tmp/omni-frames --ids 4 --steps 60
bindings/cpp/parity.sh crates/omni-desktop/tests/fixtures/v2-uses/scenes/lantern.json /tmp/omni-parity
bindings/cpp/run_evidence.sh
```

`--ids 4` is the controlled entity (its index in the scene's `entities`
array; `player-on-deck` in `spatial-test.json`). ABI v1 can list neither
entities nor light values, so the caller passes the controlled ids and,
with `--intensity`, the value light 0 is switched back on at; `parity.sh`
takes both from the Rust run. Defaults: `--steps 60 --move 1,0,0
--pan 4,-2 --zoom 1.5`, the same as the Python example.

## Linking your own program

```sh
cargo build --release -p omni-ffi          # target/release/libomni_ffi.{dylib,a}
clang++ -std=c++17 -Ibindings/cpp/include app.cpp \
  -Ltarget/release -lomni_ffi -Wl,-rpath,$PWD/target/release -o app
```

`build.sh` links its programs to a frozen copy instead (`target/cpp/lib`,
or `$OMNI_FROZEN_LIB_DIR`; on macOS with install name `@rpath/libomni_ffi.dylib`),
so a later release build does not change the library they run on.

The build produces a shared library (`libomni_ffi.dylib`) and a static one
(`libomni_ffi.a`). Only the shared library link is verified. A static link
also needs the system libraries Rust's standard library uses
(`cargo rustc -p omni-ffi --release -- --print native-static-libs` lists
them); that path is not verified.

```cpp
#include "omni.hpp"

omni::Engine engine = omni::Engine::load_path("assets/scenes/spatial-test.json");
engine.set_input(4, 1.0f, 0.0f);
engine.step(60);
engine.pan(4, -2);
engine.zoom(1.25f);
engine.render();
omni::Frame frame = engine.frame();   // width, height, cells, text
```

## Ownership

- `omni_engine_load_scene_path/json` hand a new `OmniEngine*` to the caller;
  the caller destroys it once with `omni_engine_destroy` (NULL is a no-op).
  On failure `*out` is set to NULL.
- `omni::Engine` owns that pointer. It is move-only: a move transfers the
  handle, move assignment destroys the old one first, the destructor
  destroys once. A moved-from `Engine` holds NULL; calling it throws
  `omni::Error` with `OMNI_E_NULL` ("engine is null").
- Frame data is copied out into caller buffers (`OmniCell[]`, text bytes).
  No pointer into engine memory is ever handed out. `omni_status_name`
  returns static strings; never free them.
- One thread at a time per engine. Different engines may live on different
  threads. The last-error message is per thread.

## Error policy

- Every fallible function returns `omni_status` (`OMNI_OK` = 0; values in
  `omni.h`). The failure message is read with `omni_last_error_message`
  (UTF-8, NUL-terminated, `""` before any failure; reading it never
  changes it). `omni::check` turns a non-OK status into `omni::Error`
  carrying `status()`, `status_name()` and `message()`.
- Missing file: `OMNI_E_IO`. Bad JSON or scene content: `OMNI_E_SCENE`.
  Bad UTF-8, empty path, non-finite numbers, zoom factor <= 0, setting
  input on a non-controlled entity: `OMNI_E_INVALID_ARG`. Unknown object or
  light index: `OMNI_E_NOT_FOUND`. NULL pointer: `OMNI_E_NULL`.
- A failed call changes nothing; the engine stays usable.
- Output buffers too small: `OMNI_E_BUFFER_TOO_SMALL`, the required size is
  written to `needed`/`written` and the buffer is not touched. Pass a NULL
  buffer with length 0 to ask for the size.
- Rust panics never unwind into C or C++: each entry point catches them and
  returns `OMNI_E_PANIC` with message `panic in omni-ffi: ...`. After a
  panic the engine may only be destroyed. (The default Rust panic hook
  still prints the panic to stderr.)
- Passing a pointer that is neither NULL nor valid (dangling, freed,
  wrong size) is undefined behaviour; it is not detected.

## ABI version

`OMNI_ABI_VERSION` (header) and `omni_abi_version()` (library) are both 1.
`omni::Engine::load_*` calls `omni::require_abi()` and throws if they
differ. The version is bumped on any breaking change to a symbol, struct
layout or status meaning. `OmniCell` is 16 bytes: glyph @0, fg @1, bg @4,
reserved @7, object @8 (`UINT32_MAX` = none), depth @12 (`+inf` = empty).

## Verified and not verified

Verified (see `docs/reports/engine-delivery/ffi-cpp/`): macOS 26 on Apple
M-series arm64, Apple clang 21, Rust 1.95.0, shared-library link, the
example, the C++ tests, the C11 smoke test and the Rust/C++ parity run.

Not verified: Windows, Linux, other compilers (GCC, MSVC), static linking
and big-endian targets (the `.cells` dump writes `OmniCell` memory as is).
Lamp on/off gives identical frames on this base because the core renderer
does not apply lights yet (`omni-core/src/light.rs` `irradiance` is still a
placeholder and is not called); the C ABI switches the light, but its visible effect is
unverified until core lighting is integrated.
