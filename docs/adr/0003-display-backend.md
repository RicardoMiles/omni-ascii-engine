# ADR 0003 — Display backend

Status: accepted (P0, 2026-12-03)

## Context
The desktop view must show the `CharacterFrame` on macOS tonight and stay
portable to Windows/Linux. A CPU path must work without a discrete GPU.

## Decision
- `winit 0.30` for window, input and event loop.
- `softbuffer 0.4` to present a CPU `u32` pixel buffer.
- `fontdue 0.9` to rasterise glyphs of one redistributable monospace font
  (W4 picks it; OFL or similar, licence file committed in `assets/fonts/`).
- Pre-bake glyph tiles per (glyph, fg, bg) and blit rows; no per-pixel work
  beyond copying once a tile is cached.
- `png 0.18` lets the desktop binary dump exactly the presented pixels
  (`--dump-png`) for evidence without screen-recording permission.
- Headless output (`omni-cli`) writes text and JSON from the same frame.

Locked versions (Cargo.lock, P0): winit 0.30.13 (Apache-2.0), softbuffer
0.4.8 (MIT OR Apache-2.0), fontdue 0.9.5 (MIT OR Apache-2.0 OR Zlib),
png 0.18.1 (MIT OR Apache-2.0).

## Alternatives
- wgpu/pixels: GPU texture upload; more moving parts and a GPU requirement for
  little gain at this grid size. Deferred.
- Terminal output (crossterm): useful later as a second backend; colour and
  font control vary by terminal, so not the primary evidence path.
- macroquad/minifb: fewer controls over the event loop and font licensing.

## Cost
CPU blitting cost grows with window pixels (Retina 2×). Must be measured and
reported separately from the core (A9).

## Verification
Real window run with screenshots/dumps of both scenes; frame timing split into
core vs present vs full loop.
