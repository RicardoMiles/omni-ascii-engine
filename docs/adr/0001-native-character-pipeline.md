# ADR 0001 — Native character pipeline

Status: accepted (P0, 2026-12-03)

## Context
The product is an ASCII-native engine. Its core promise is that the character
grid is the unit of computation, not a filter over a 3D image. Requirement A1
asks for a reusable core that produces a `CharacterFrame` without a window or a
traditional pixel frame.

## Decision
The core computes, for every character cell, which 3D surface it sees and with
what material, and writes the glyph and colours straight into a
`CharacterFrame` cell. The chain is: `World` → `Camera` (per-cell ray) →
per-cell depth contest → face/material → `CharacterFrame` → backend.
Backends (desktop, CLI) only consume `CharacterFrame`. The desktop backend turns
glyphs into pixels with a glyph cache; that pixel buffer holds already-chosen
characters and is the only pixel buffer in the system.

## Alternatives
- Rasterise with a 3D API, then map luminance to characters (classic "ASCII
  shader"). Rejected: forbidden by the steering; resolution-bound; loses object
  ids and exact depth per cell; requires a GPU path.
- Draw sprites in back-to-front order (painter's algorithm). Rejected: order-
  dependent and wrong for bridges and intersecting boxes (A2).

## Cost
Resolution of the world view equals the character grid; sub-cell detail is
lost by design. Lighting is limited to per-face material styles tonight.

## Verification
`render` is a pure function of `(World, Camera)` into a frame, testable
without a window (`omni-cli` headless export, `tests/render_*`). No crate in the
core path depends on a graphics API.
