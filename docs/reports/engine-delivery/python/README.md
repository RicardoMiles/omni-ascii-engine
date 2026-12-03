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

## Files per scene

- `moved`, `lamp-off`, `lamp-on` (lit scenes only), `pan`, `zoom`,
  `reset`, `after-error`: `.txt` frame text, `.cells` raw 16-byte
  `OmniCell` records, `.size` = `W H`.
- `run.json`: library path, Python version, parameters, per-frame counts
  (non-space glyphs, cells with objects, distinct colours/objects), log of
  the error case (`NotFoundError`), recovery and use-after-close.
- `rust-moved.json` / `.txt`: `omni-cli render --steps 60 --move 1,0,0`
  (Rust public API, no FFI) for the same scene, seed and input.

Compare any two frames: `python -m omni_ascii.compare A B` (`.cells` or
omni-cli JSON; exit 0 = identical in every byte).

## Current status (see `commands.log` for the run this describes)

- `spatial-test` (v1, controlled character): full-cell and text parity with
  Rust: IDENTICAL. Movement, pan, zoom, reset, error and close checks pass.
- `lantern` (v2 fixture from `crates/omni-desktop/tests/fixtures/v2-uses`,
  external `uses` asset library + one point light, no controlled entity):
  loads through `uses`; full-cell and text parity with Rust: IDENTICAL.
  **Lamp off/on gives identical frames**: the renderer on this base does
  not use lights yet (`omni-core/src/render.rs` has no light term), so
  `test_light_toggle_changes_frame` FAILS. This is the honest gate; it
  should pass once the core lighting work is integrated.
- A v2 scene in `assets/scenes` with a character and lamp does not exist on
  this base yet; rerun `run_evidence.sh` when it does.

## Limits

- The Rust reference is `omni-cli`, which has no camera or light flags, so
  Rust-vs-Python cell parity covers load + input + steps. The `lamp-*`,
  `pan`, `zoom` frames are saved in the same canonical format for the C++
  and any Rust scenario example to compare against.
- The ABI has no seed override; the seed is the scene file's `seed`.
- Linux, Windows, other Python versions: not run.
