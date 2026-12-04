# C++ binding evidence (F4, F6)

Produced by `bindings/cpp/run_evidence.sh` on the commit in
`environment.txt` (macOS 26.6 arm64, Apple M2 Pro, Apple clang 21,
Rust 1.95.0, shared `libomni_ffi.dylib`). Every command and its full
output is in `commands.log`. No performance measured.

## Commands

```sh
bindings/cpp/build.sh        # cargo build --release -p omni-ffi; clang++/clang builds; runs test_omni + c_smoke
bindings/cpp/parity.sh assets/scenes/spatial-test.json <out>
bindings/cpp/parity.sh crates/omni-desktop/tests/fixtures/v2-uses/scenes/lantern.json <out>
OMNI_FFI_LIB=target/release/libomni_ffi.dylib PYTHONPATH=bindings/python \
  python3 bindings/python/examples/run_scene.py <scene> --out <out>/python
```

## Results

| Check | Result | Evidence |
|---|---|---|
| C++ tests (`tests/test_omni.cpp`): ABI version, `OmniCell` size/offsets, IO/scene/UTF-8/null errors, NOT_FOUND object/light, non-finite pan/input/zoom, bad light intensity, too-small buffers write nothing, moved-from use = `OMNI_E_NULL`, move assign, 100x create/render/destroy, determinism | 14460 checks, 0 failures | `commands.log` |
| C11 compile and run of `omni.h` (`tests/c_smoke.c`) | exit 0 | `commands.log` |
| Example on `spatial-test` (v1, controlled character id 4) | runs; error case `OMNI_E_IO`, unknown id `OMNI_E_NOT_FOUND` with tick unchanged, release by move, use after release `OMNI_E_NULL` | `spatial-test/cpp-stdout.txt` |
| Example on `lantern` (v2, external `uses` asset library, 1 point light) | runs; lamp off/on calls succeed | `lantern/cpp-stdout.txt` |
| Rust public API vs C++: frame size, text, every cell (glyph, fg, bg, object, depth f32 bits), all stages | IDENTICAL, both scenes | `<scene>/diff-result.txt` |
| Rust public API vs C ABI in-process, same fields | pass | `crates/omni-ffi/tests/ffi_parity.rs`, `commands.log` |
| Python example (same library, same defaults) vs C++ | IDENTICAL, all files, both scenes | `<scene>/python-vs-cpp.txt` |

Stages: `moved` (set_input on every controlled id, 60 steps), `lamp-off`,
`lamp-on` (light 0, scenes with lights), `pan` (4, -2 cells), `zoom` (x1.5),
`reset`, `after-error`. Changed-cell counts between stages: `<scene>/effects.txt`.

- `spatial-test`: start -> moved 65 cells, moved -> pan 3203, pan -> zoom
  6161, reset and after-error equal moved.
- `lantern`: lamp-off and lamp-on frames are identical to moved (0 cells).
  The core renderer on this base does not apply lights yet, so the light
  switch has no visible effect. That is a core gap (not a binding one) and
  stays open until core lighting is integrated; rerun this script then.
  The fixture has no controlled entity, so movement is shown on
  `spatial-test` only.

## Files

`<scene>/rust/` and `<scene>/cpp/`: `NAME.txt` frame text and `NAME.size`
(`W H`). `<scene>/cpp/NAME.cells`: raw 16-byte little-endian `OmniCell`
records (the Rust `.cells` are byte-identical; their sha256 is in
`diff-result.txt`, so they are not stored twice). Compare any two with
`python -m omni_ascii.compare A B`.

## Not verified

Windows, Linux, GCC/MSVC, static linking, big-endian targets, a v2 scene
with both a controlled character and a lamp (none exists in `assets/scenes`
on this base), and the visible effect of the lamp switch.
