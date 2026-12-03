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

## Current status (see `commands.log` for the run this describes)

- Unit tests: 33 run, 0 failed, 0 skipped (`commands.log`).
- `spatial-test` (v1, controlled character id 4, no lights): Python vs
  `omni-cli`: full cells and text IDENTICAL. Three-language scenario
  (moved, pan, zoom, reset, after-error): 15/15 files identical.
- `lantern` (v2 fixture `crates/omni-desktop/tests/fixtures/v2-uses`,
  external `uses` asset library + one point light, no controlled entity):
  loads through `uses`; Python vs `omni-cli` IDENTICAL; three-language
  scenario (adds lamp-off, lamp-on at the scene's intensity 3): 21/21
  files identical. Lamp off changes 4 cells' colours only: `lamp-off.txt`
  and `lamp-on.txt` are the same bytes while their `.cells` differ, which
  is why the parity compares every cell, not only text.
- Not yet run: a v2 scene in `assets/scenes` with both a walking character
  and a lamp (none exists on this base). Rerun `run_evidence.sh` when one
  lands; it picks up every `"version": 2` scene there.

## Limits

- `omni-cli` has no camera or light flags; camera and light stages are
  compared through the shared `parity3` scenario instead.
- The ABI has no seed override; the seed is the scene file's `seed`.
- Linux, Windows, other Python versions: not run.
