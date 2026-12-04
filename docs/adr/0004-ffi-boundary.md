# ADR 0004 — Future FFI boundary (C ABI, C++, Python)

Status: superseded. Originally accepted as design only in P0 (2026-12-03).
The proposal below records that historical design, not the current implementation.

> Superseded by [ADR 0006](0006-c-abi-facade-v1.md) (2026-12-03, engine-delivery):
> C++/Python bindings are implemented using a single-handle C ABI facade.
> Python uses ctypes rather than the PyO3 proposal below. See the current
> [C++](../../bindings/cpp/README.md) and [Python](../../bindings/python/README.md)
> usage guides and the [demo-vq-9 validation record](../reports/engine-delivery/release-demo-vq-9.md).
> This ADR is kept as round-1 history.

## Context
C++ integration is the second priority, Python the third. Neither may get a
parallel renderer, and per-character hot loops must stay in Rust.

## Decision
- A future `omni-ffi` crate exposes a C ABI over the same `omni-core` API:
  opaque handles (`OmniWorld*`, `OmniSim*`, `OmniCamera*`, `OmniFrame*`),
  explicit `create`/`destroy` pairs, error codes plus a thread-local last-error
  string, an ABI version function, and `catch_unwind` at every entry so no panic
  crosses the boundary.
- Frames are exposed as a read-only pointer + length of a `#[repr(C)]` cell
  struct owned by Rust, valid until the next render or destroy.
- C++ gets a header-only RAII wrapper over that C ABI. Python uses PyO3/maturin
  calling the same core (or the C ABI), passing whole frames, never per cell.
- The core API stays free of Rust-only types at its outer edge where cheap
  (ids are integers, colours are `u8` triples).

## Alternatives
- cxx crate: good for C++ only; a C ABI serves both C++ and other languages.
- Rewrite core in C++: rejected (duplicate engines).

## Cost
Handle-based APIs add copying at the boundary and versioning discipline.

## Verification (later phase)
C and C++ smoke tests linking the static library; Python wheel test rendering
both scenes and comparing with the Rust golden frames.
