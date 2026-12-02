# Performance report — native character prototype

First measured 2026-12-03 05:45 UTC on `1042c3f`. **Re-measured 2026-12-03 06:00–06:08 UTC
on the slot #16 code** (swept collision, render budget, getrusage RSS); all numbers below are
from that run unless marked. Release profile (`cargo build --workspace --release --locked`,
`opt-level=3`, line-table debug info). An independent reviewer reproduced the first run within
about 3% (`.local/review/r4-perf.md`, raw data `.local/r4b/`, not committed).

## Machine and setup

| Item | Value |
|---|---|
| Machine | Apple M2 Pro (8 performance + 4 efficiency cores), 16 GB, macOS 26.6 |
| Displays | built-in Liquid Retina XDR (3456×2234, scale 2) and a 3840×2160 external display |
| Host state | macOS memory-pressure WARN; other agent sessions were active |
| Rust | 1.95.0, single thread, no SIMD |
| Scene | `assets/scenes/bench-1000.json`: 1 000 boxes (99 waypoint movers, 901 static) from the seeded generator `assets/scenes/gen/bench_gen.rs`, fixed camera from the scene file |
| Protocol | 100 warm-up frames, then 1 000 timed frames; each frame = 1 `Simulation::step` (FIXED_DT 1/60 s) + 1 `render` into a reused frame; `std::time::Instant`; nearest-rank percentiles |
| Font | JetBrains Mono Regular (OFL-1.1), 9 px logical → 11×22 px cells at scale 2 |
| Window | 160×90 cells = 1760×1980 physical px (880×990 logical), `ControlFlow::Poll` for the bench |
| RSS | peak `ru_maxrss` from `getrusage(RUSAGE_SELF)` (the binaries' `rss_kib`), cross-checked with `/usr/bin/time -l` "maximum resident set size" |
| CPU | `/usr/bin/time -l` user + sys over real for the whole process |

Span definitions (desktop): `character_generation` = core `render()`; `glyph_presentation` =
surface resize + `buffer_mut()` + tile blit into the softbuffer buffer; `present` = softbuffer
`present()`, including compositor/vsync waiting; `full_frame` = start-to-start interval.

## Results vs targets (160×90, 1 000 entities)

| Measure | median | p95 | max | Target | Verdict |
|---|---|---|---|---|---|
| Simulation (core bench) | 0.007 ms | 0.010 ms | 0.025 ms | — | — |
| Character generation (core bench) | 0.328 ms | 0.367 ms | 0.448 ms | — | — |
| **Core total** (sim + char gen) | 0.335 ms | **0.375 ms** | 0.453 ms | p95 ≤ 16.7 ms | **PASS** |
| Glyph presentation (desktop) | 2.214 ms | 2.308 ms | 2.378 ms | — | — |
| softbuffer `present()` | 9.613 ms | 9.974 ms | 10.507 ms | — | — |
| **Full window frame** | 12.258 ms | **12.692 ms** | 13.273 ms | p95 ≤ 33.3 ms | **PASS** |
| **Peak RSS**, desktop | 167.0 MiB (getrusage 170 976 KiB; `time -l` 166.97 MiB) | | | ≤ 256 MiB | **PASS** |
| Peak RSS, headless core bench | 3.1 MiB | | | — | — |
| CPU, desktop bench (`Poll`) | 12.38 s user + 1.23 s sys over 14.26 s real ≈ 95% of one core | | | — | — |
| CPU, core bench | 0.37 s user over 0.39 s real (single thread) | | | — | — |

Last frame stats: 774 visible objects, 2 810 cells hit, 15 605 ray/AABB tests, not truncated.
`Poll` busy-loops one core for the benchmark; the interactive viewer waits on a timer instead.

## Grid sweep (core only, same scene and camera)

| Grid | sim p95 | char gen median / p95 / max | core p95 | cells hit | ray tests | Peak RSS |
|---|---|---|---|---|---|---|
| 80×45 | 0.011 ms | 0.249 / 0.309 / 0.366 ms | 0.315 ms | 2 293 | 11 518 | 3.0 MiB |
| 160×90 | 0.010 ms | 0.328 / 0.367 / 0.448 ms | 0.375 ms | 2 810 | 15 605 | 3.1 MiB |
| 240×135 | 0.010 ms | 0.350 / 0.390 / 0.469 ms | 0.397 ms | 2 813 | 15 594 | 3.5 MiB |

With the scene camera the whole field already fits at 160×90, so 240×135 adds empty cells
but few hits. (The first run's 240×135 max of 3.76 ms did not recur in this run, the earlier
rerun, or the reviewer's 3 runs; it was host noise.)

## Worst cases (160×90)

The bench camera covers about 20% of the cells. Two harder cases were measured; their scene
files are in `docs/reports/bench/scenes/` (made by the reviewer, copies of bench-1000 with only
the camera zoom changed, plus a synthetic scene).

| Case | cells hit | ray tests | core p95 | full frame p95 | vs targets |
|---|---|---|---|---|---|
| bench-1000 at zoom 3 (97% of cells covered, 554 visible) | 13 944 | 46 660 | 1.008 ms | 13.368 ms | PASS |
| Synthetic: 1 000 nested, overlapping 80×80 boxes, zoom 3 (depth complexity ≈1 000) | 13 874 | 8 054 534 | **120.8 ms** | **135.1 ms** (300 frames) | **FAIL** both |

**Measured limit and cause.** Render cost is linear in ray tests, about 15 ns each. Each
box tests every cell of its projected rectangle, and there is no per-cell early-out or
coarse culling, so stacking many large boxes over the same cells multiplies work. The core
budget is crossed at about 1.1 M ray tests per frame. The required 1 000-simple-entity scene
stays at 1.0 ms or less at every reachable zoom (the reviewer swept zoom 0.25–64). The
synthetic case is outside the benchmark protocol but is a real limit. A hostile scene is capped
by `MAX_RAY_TESTS` = 20 M tests per frame, about 0.3 s, after which `render` stops and reports
`truncated`. Follow-up (ADR 0002): per-tile depth early-out or a coarse spatial grid over projected rects.

## Other scenes (desktop, 160×90)

| Scene | entities | char gen p95 | glyph presentation p95 | full frame p95 | Peak RSS |
|---|---|---|---|---|---|
| courtyard | 33 | 0.286 ms | 2.328 ms | 12.567 ms | 153.4 MiB |
| bench-1000 | 1 000 | 0.378 ms | 2.308 ms | 12.692 ms | 167.0 MiB |

Core-only at 160×90: courtyard p95 0.275 ms, spatial-test p95 0.159 ms.

## Interpretation and limits

- On the protocol scene the core is about 44× under budget. The full frame is dominated by
  `present()` (~10 ms of 12.7 ms), which includes the macOS compositor; the tile blit is
  2.3 ms for 3.5 M physical pixels.
- vsync: the full-frame interval (~12.3 ms median) is below one 60 Hz period and above one
  120 Hz period, so `present()` includes compositor waiting and copying, not only CPU work.
  No vsync-off comparison was possible through softbuffer.
- Desktop RSS (~153–167 MiB) is mostly window/compositor surfaces and system frameworks;
  the headless core peaks at about 3 MiB. macOS also reports a lower "peak memory footprint"
  (~94 MB per the reviewer); max RSS is the conservative figure.
- Only this M2 Pro was measured. Low-end hardware, Windows and Linux are **not verified**.
- Raw per-frame samples (ns): `docs/reports/bench/*-samples.json`; summaries `*.json`;
  `/usr/bin/time -l` output `*.time.txt`.

## Reproduce

```
cargo build --workspace --release --locked
/usr/bin/time -l ./target/release/omni-cli bench assets/scenes/bench-1000.json --warmup 100 --frames 1000 --grid 160x90 --samples core.json
/usr/bin/time -l ./target/release/omni-desktop assets/scenes/bench-1000.json --bench --warmup 100 --frames 1000 --samples desktop.json
./target/release/omni-cli bench docs/reports/bench/scenes/adversarial-1000-z3.json --grid 160x90
```
