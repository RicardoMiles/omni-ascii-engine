# Performance report — native character prototype

Measured 2026-12-03 05:45–05:48 UTC on integrated commit `1042c3f` (slot #14), release
profile (`cargo build --workspace --release --locked`, `opt-level=3`, line-table debug info).

## Machine and setup

| Item | Value |
|---|---|
| Machine | Apple M2 Pro (8 performance + 4 efficiency cores), 16 GB, macOS 26.6 |
| Displays | built-in Liquid Retina XDR (3456×2234, scale 2) and a 3840×2160 external display |
| Host state | macOS memory-pressure WARN during the run; other agent sessions were active |
| Rust | 1.95.0, single thread, no SIMD |
| Scene | `assets/scenes/bench-1000.json` (1 000 boxes from the seeded generator `assets/scenes/gen/bench_gen.rs`), fixed camera from the scene file |
| Protocol | 100 warm-up frames, then 1 000 timed frames; each frame = 1 `Simulation::step` (FIXED_DT 1/60 s) + 1 `render` into a reused frame; `std::time::Instant`; nearest-rank percentiles |
| Font | JetBrains Mono Regular (OFL-1.1), 9 px logical → 11×22 px cells at scale 2 |
| Window | 160×90 cells = 1760×1980 physical px (880×990 logical), `ControlFlow::Poll` |
| RSS method | `/usr/bin/time -l` "maximum resident set size" (getrusage `ru_maxrss`, bytes on macOS). The binaries' own `rss_kib` field is `null` because `ps` is blocked in this sandbox. |

## Results vs targets (160×90, 1 000 entities)

| Measure | median | p95 | max | Target | Verdict |
|---|---|---|---|---|---|
| Simulation (core bench) | 0.007 ms | 0.010 ms | 0.047 ms | — | — |
| Character generation (core bench) | 0.332 ms | 0.367 ms | 0.448 ms | — | — |
| **Core total** (sim + char gen) | 0.338 ms | **0.375 ms** | 0.455 ms | p95 ≤ 16.7 ms | **PASS** |
| Glyph presentation (tile blit, desktop) | 2.189 ms | 2.293 ms | 2.497 ms | — | — |
| softbuffer `present()` incl. compositor | 9.647 ms | 10.022 ms | 10.618 ms | — | — |
| **Full window frame** (start-to-start) | 12.276 ms | **12.667 ms** | 13.231 ms | p95 ≤ 33.3 ms | **PASS** |
| **Peak RSS**, desktop run | 166.5 MiB (174 587 904 B) | | | ≤ 256 MiB | **PASS** |
| Peak RSS, headless core bench | 3.2 MiB (3 309 568 B) | | | — | — |

Last frame stats: 774 visible objects, 2 810 cells hit, 15 605 ray/AABB tests.

## Grid sweep (core only, same scene and camera)

| Grid | sim p95 | char gen median / p95 / max | core p95 | cells hit | ray tests | Peak RSS |
|---|---|---|---|---|---|---|
| 80×45 | 0.010 ms | 0.245 / 0.274 / 0.354 ms | 0.281 ms | 2 293 | 11 518 | 2.9 MiB |
| 160×90 | 0.010 ms | 0.332 / 0.367 / 0.448 ms | 0.375 ms | 2 810 | 15 605 | 3.2 MiB |
| 240×135 | 0.017 ms | 0.359 / 0.762 / 3.756 ms | 0.789 ms | 2 813 | 15 594 | 3.5 MiB |

The 240×135 tail (max 3.76 ms) did not repeat: an immediate rerun gave core
0.362 / 0.399 / 0.494 ms (median / p95 / max). That points to host scheduling noise
under memory pressure, not the renderer. Both runs are reported. With the scene camera
the whole bench field already fits at 160×90, so 240×135 adds empty cells but few hits.
Cost tracks covered cells and ray tests, as ADR 0002 predicts.

## Other scenes (desktop, 160×90)

| Scene | entities | char gen p95 | glyph presentation p95 | full frame p95 | Peak RSS |
|---|---|---|---|---|---|
| courtyard | 33 | 0.286 ms | 2.308 ms | 12.532 ms | 166.0 MiB |
| bench-1000 | 1 000 | 0.380 ms | 2.293 ms | 12.667 ms | 166.5 MiB |

Core-only 160×90: courtyard p95 0.276 ms, spatial-test p95 0.161 ms.

## Interpretation and limits

- The core is about 44× under its budget. The full frame is dominated by `present()`
  (~10 ms of 12.7 ms), which includes the macOS compositor; the tile blit is 2.3 ms for
  3.5 M physical pixels.
- vsync: the full-frame interval (~12.3 ms median) is below one 60 Hz period and above
  one 120 Hz period. The present time therefore includes compositor waiting and copying,
  so it is not pure CPU cost. The run used `Poll`, so no frame-pacing sleep is included.
  No vsync-off comparison was possible through softbuffer.
- The ~166 MiB desktop RSS is mostly the window/compositor surfaces and frameworks
  (headless core peak is 3.2 MiB). That is under target but not small.
- Only this M2 Pro machine was measured. Low-end hardware, Windows and Linux are **not
  verified**.
- The bench camera shows ~20% of cells covered. A view that fills every cell would raise
  ray tests; that case was not measured.
- Raw per-frame samples (ns) are in `docs/reports/bench/*-samples.json`, with summaries
  `*.json` and the `/usr/bin/time -l` output `*.time.txt`.

## Reproduce

```
cargo build --workspace --release --locked
/usr/bin/time -l ./target/release/omni-cli bench assets/scenes/bench-1000.json --warmup 100 --frames 1000 --grid 160x90 --samples core.json
/usr/bin/time -l ./target/release/omni-desktop assets/scenes/bench-1000.json --bench --warmup 100 --frames 1000 --samples desktop.json
```
