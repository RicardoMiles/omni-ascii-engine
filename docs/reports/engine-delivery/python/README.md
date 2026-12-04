# Python binding evidence (F5, F6)

Produced by `bindings/python/run_evidence.sh` on the commit named in
`environment.txt`; every command and its full output is in `commands.log`.
Platform actually run: see `environment.txt` (macOS arm64, CPython 3.12).
No performance measured.

## What ran

| Check | Result | Evidence |
|---|---|---|
| Build `cargo build -p omni-ffi --release` | done | `commands.log` |
| `pip install -e bindings/python` into a venv, import from `/tmp` | abi 1, lib from `target/release` | `commands.log` |
| `python -m unittest discover -s bindings/python/tests -v` | see `commands.log` (counts and skips) | `commands.log` |
| Example scenario per scene | frames + `run.json` | `<scene>/` |
| Rust parity, full cells (size, glyph, fg, bg, object, depth bits) | `IDENTICAL` | `<scene>/rust-moved.json` vs `<scene>/moved.cells` |
| Rust parity, text bytes | `cmp` exit 0 | `<scene>/rust-moved.txt` vs `<scene>/moved.txt` |
| Rust + C++ + Python parity, shared scenario (move, lamp off/on, pan, zoom, reset, after-error) | every `.txt`/`.size`/`.cells` identical, sha256 listed | `<scene>/parity3/parity3-result.txt` |

## Files per scene

- `moved`, `lamp-off`, `lamp-on` (lit scenes only), `pan`, `zoom`,
  `reset`, `after-error`: `.txt` frame text, `.cells` raw 16-byte
  `OmniCell` records, `.size` = `W H`.
- `run.json`: library path, Python version, parameters, per-frame counts
  (non-space glyphs, cells with objects, distinct colours/objects), log of
  the error case (`NotFoundError`), recovery and use-after-close.
- `rust-moved.json.gz` / `.txt`: `omni-cli render --steps 60 --move 1,0,0`
  (Rust public API, no FFI) for the same scene, seed and input.
- `parity3/`: `bindings/python/parity3.sh` output. `rust/` from the Rust
  public API (`crates/omni-ffi/tests/ffi_parity.rs`, plus `params.txt`
  and `effects.txt` = changed-cell counts per stage), `cpp/` from
  `bindings/cpp/examples/scene_example.cpp`, `py/` from
  `bindings/python/examples/run_scene.py` with the same `params.txt`.
  `.txt`/`.size` are kept for all three; `.cells` matched by sha256 in
  `parity3-result.txt`, so only `rust/*.cells.gz` is kept.

Compare any two frames: `python -m omni_ascii.compare A B` (raw `.cells`
with `.size`, or omni-cli JSON, optionally `.gz`; exit 0 = identical in
every byte).

## Current status (main 4581635, run 2026-12-03 22:18 UTC; see `commands.log`)

- Unit tests: 33 run, 0 failed, 0 skipped. The scene loops now include
  every v2 scene in `assets/scenes`.
- Three-language parity (Rust public API, C++ example, Python), every
  `.txt`/`.size`/`.cells` byte-identical:

| Scene | Grid | Files identical | Notes |
|---|---|---|---|
| `lantern-lane` (v2, 5 `uses` libraries, 6 lights, `wanderer` on waypoints) | 240x68 | 21/21 | walker: 1900 cells change start -> moved (60 steps); lamp 0 off: 2561 cells change, on again restores; pan/zoom change all 16320 cells; reset restores |
| `lantern-lane-lamp-off` | 240x68 | 21/21 | variant |
| `lantern-lane-lamp-blocked` | 240x68 | 21/21 | variant |
| `hill-corner` (v2) | 240x68 | 21/21 | |
| `lantern` (v2 test fixture, `uses` + 1 light) | 160x90 | 21/21 | lamp changes 4 cells' colours; text unchanged |
| `spatial-test` (v1, controlled id 4) | 160x90 | 15/15 | no lights |

  Change counts are from `<scene>/parity3/rust/effects.txt`.
- Python vs `omni-cli` (no FFI), full cells and text: IDENTICAL for all six.
- Error and lifetime, per scene in `<scene>/parity3/py-stdout.txt`:
  `NotFoundError` (status 6) for an unknown id. After it the tick is
  unchanged and the `after-error` frame equals `reset`. A double `close()`
  is a no-op, and use after close raises `EngineClosedError`.
  C++ (`cpp-stdout.txt`): `OMNI_E_IO` for a missing file, `OMNI_E_NOT_FOUND`,
  moved-from handle invalid, use after release `OMNI_E_NULL`.
- `lantern-lane` has no controlled entity. Its character walks by scene
  waypoints, so `set_input` movement is shown on `spatial-test` only.

## Limits

- `omni-cli` has no camera or light flags; camera and light stages are
  compared through the shared `parity3` scenario instead.
- The ABI has no seed override; the seed is the scene file's `seed`.
- Linux, Windows, other Python versions: not run.
