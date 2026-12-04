# omni-ascii — Python bindings

`omni_ascii` is a ctypes wrapper over the omni-ffi C ABI v1 shared library
(`crates/omni-ffi`, ADR 0006). Scene loading, simulation, camera, lights and
character rendering all run in the same Rust core the Rust and C++ APIs use.
Python only passes arguments and bulk-copies the finished frame.
No third-party Python packages are needed at runtime.

## Build and install

```sh
# 1. Build the shared library (from the repo or worktree root).
cargo build -p omni-ffi --release
#    -> target/release/libomni_ffi.dylib (macOS), libomni_ffi.so (Linux),
#       omni_ffi.dll (Windows)

# 2a. Editable install into a venv (pip fetches setuptools for the build).
python3 -m venv .local/py-venv
.local/py-venv/bin/pip install -e bindings/python

# 2b. Or no install at all.
PYTHONPATH=bindings/python python3 -c "import omni_ascii; print(omni_ascii.abi_version())"
```

Library lookup order: `load_library(path)` if called first, then the
`OMNI_FFI_LIB` environment variable (full file path), then
`target/release/<libname>` in the nearest parent directory of the package
that has one. On load the package declares all 18 v1 symbols, checks
`omni_abi_version() == 1` (else `AbiMismatchError`) and the 16-byte
`OmniCell` layout and field offsets.

## Use

```python
from omni_ascii import Engine, NotFoundError

with Engine.load_path("assets/scenes/spatial-test.json") as eng:
    eng.set_input(4, 1.0, 0.0, 0.0)   # object id = entity index in the scene
    eng.step(60)                        # fixed ticks; eng.tick() -> 60
    eng.light_set(0, False, 1.0)        # if eng.light_count() > 0
    eng.camera_pan(4, -2); eng.camera_zoom(1.5); eng.camera_reset()
    eng.render()
    w, h = eng.frame_size()
    text = eng.text()                   # each row ends with "\n"; same bytes as Rust to_text
    cells = eng.cells()                 # ctypes array of OmniCell, len w*h
    raw = bytes(cells)                  # 16-byte records, for numpy/hashing
```

`Engine.load_json(str_or_bytes)` loads inline JSON (v2 `uses` libraries are
not resolved; use `load_path` for those). The seed comes from the scene
file; ABI v1 has no seed override.

## Errors

Every non-OK status raises a subclass of `OmniError` with `.status`,
`.status_name` and `.message` (the library's thread-local last-error text,
read right after the failed call).

| Status | Exception | Also a |
|---|---|---|
| 1 `OMNI_E_NULL` | `NullPointerError` | |
| 2 `OMNI_E_INVALID_ARG` | `InvalidArgumentError` | `ValueError` |
| 3 `OMNI_E_SCENE` | `SceneError` | |
| 4 `OMNI_E_IO` | `OmniIOError` | `OSError` |
| 5 `OMNI_E_BUFFER_TOO_SMALL` | `BufferTooSmallError` (wrapper retries; seeing it is a bug) | |
| 6 `OMNI_E_NOT_FOUND` | `NotFoundError` | `LookupError` |
| 7 `OMNI_E_PANIC` | `PanicError` (only `close()` is still safe) | |
| 99 `OMNI_E_UNIMPLEMENTED` | `UnimplementedError` | `NotImplementedError` |
| — use after close | `EngineClosedError` | `ValueError` |

Integers outside `u32` (negative steps, ids, light indices) and paths with a
NUL byte raise `InvalidArgumentError` before calling the library, because
ctypes would otherwise wrap or truncate them silently.

## Lifetime and threads

- An `Engine` owns one `OmniEngine*` from load until `close()`.
- `close()` is idempotent; a `with` block closes on exit, also on exceptions.
- Every method after close raises `EngineClosedError` without calling the
  library, so the freed handle is never passed again.
- `__del__` closes a forgotten engine as a safety net only.
- Frames returned by `cells()`/`text()` are Python-owned copies; they stay
  valid after later renders and after close.
- Use an engine from one thread at a time.

## Example and tests

```sh
PYTHONPATH=bindings/python python3 bindings/python/examples/run_scene.py \
    assets/scenes/spatial-test.json --out /tmp/py-spatial
python3 -m unittest discover -s bindings/python/tests -v
python3 -m omni_ascii.compare A.cells B.json   # full-frame diff, exit 0 = identical
bindings/python/parity3.sh assets/scenes/spatial-test.json /tmp/p3  # Rust vs C++ vs Python
bindings/python/run_evidence.sh                 # rebuild all evidence in docs/reports/engine-delivery/python
```

`run_scene.py` loads a scene, moves every controlled entity, steps, toggles
light 0 off/on (if any), pans/zooms/resets the camera, triggers an unknown
object error, checks recovery, closes twice and checks use-after-close. It
writes `NAME.txt`, `NAME.cells`/`NAME.size` (raw `OmniCell` records) and
`run.json` per frame. Tests skip themselves when the library is missing or
is only the ABI skeleton; `test_parity.py` compares every cell (size,
glyph, fg, bg, object, depth bits) and the text with
`target/release/omni-cli render --format json`; `test_example.py` runs
`run_scene.py` as a script under the interpreter running the tests.

`parity3.sh` and `run_evidence.sh` do not load `target/release` directly:
`bindings/cpp/build.sh` copies the library into the run's own directory
(`<out>/lib`, or `$OMNI_FROZEN_LIB_DIR`) and C++ and Python both load that
copy, so a concurrent `cargo build --release` cannot swap or remove it
mid-run. Still run one build at a time.

## Verified / not verified

Evidence of real runs lives under `docs/reports/engine-delivery/python/`.
Only what that directory records is verified (macOS arm64, CPython 3.12).
The unit tests and the example also ran on the system CPython 3.9.6
(`docs/reports/engine-delivery/r12-evidence/`). Linux, Windows and other
Python versions are not verified.
