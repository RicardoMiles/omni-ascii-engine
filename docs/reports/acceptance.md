# Acceptance report — native character prototype

Date: 2026-12-03 (UTC 06:05). Code: commit `7d5f15d` (slot #16), plus this report in slot #17.
Requirements: `.kiro/specs/native-character-prototype/requirements.md` (A1–A12).

## Hardware and toolchain

| Item | Value |
|---|---|
| Machine | Apple M2 Pro (8P + 4E cores), 16 GB RAM, macOS 26.6 |
| Displays | built-in Liquid Retina XDR 3456×2234 (scale 2) + 3840×2160 external |
| Toolchain | rustc / cargo 1.95.0 (`rust-toolchain.toml`), `Cargo.lock` committed |
| Window backend | winit 0.30.13 + softbuffer 0.4.8; glyphs by fontdue 0.9.5 from JetBrains Mono 2.304 (OFL-1.1) |

Only this machine was used. **Windows, Linux and low-end hardware are not verified.**

## Final checks (slot #16 tree, log `.local/checks/slot16.txt`)

| Command | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | exit 0 |
| `cargo test --workspace --locked` | exit 0: 159 passed, 0 failed, 1 ignored |
| `cargo build --workspace --release --locked` | exit 0 |

Independent reviews (read-only workers that wrote none of the code):
- `.local/review/r4-audit.md`: A1–A12 audit of `62cec99`, with 27 hostile scenes. It found D1 (collision tunnelling/stall) and D2 (unbounded render work), both fixed in #16.
- `.local/review/r4-perf.md`: performance and determinism reproduction. The numbers reproduced within about 3%, and frames were byte-identical across runs and processes.

These review files are local working notes (`.local/` is git-ignored). Their conclusions are summarised here.

## Verdicts

| ID | Verdict | Evidence | Commands | Limits / follow-up |
|---|---|---|---|---|
| A1 Reusable core produces `CharacterFrame` directly; no window, no 3D pixel frame | **PASS** | `crates/omni-core/src/render.rs` writes glyph/fg/bg/depth/object straight into frame cells; `omni-core` depends only on glam, thiserror and optional serde; no I/O in core (audit grep). Headless output `crates/omni-scene/tests/golden/*.txt`, `*.debug.json`. Pipeline: `design.md` §1, ADR 0001. | `./target/release/omni-cli render assets/scenes/courtyard.json` (byte-identical to `courtyard-t0.txt`) | The desktop pixel buffer holds only glyph tiles copied from the frame (allowed by tech.md). |
| A2 Explicit XYZ; height, occlusion, bridge over/under; draw order irrelevant | **PASS** | `crates/omni-core/tests/render_occlusion.rs`: swapped insertion order, same XY with different Z, bridge from above and side, intersecting, coplanar tie, edge rays, touching, brute-force oracle on random worlds. Tolerances and tie-break: ADR 0002, `design.md` §5, §12. | `cargo test -p omni-core --test render_occlusion --locked` | Exact coplanar ties go to the lower ObjectId, which depends on file order (by design). Boxes only. |
| A3 Fixed oblique view; pan, zoom, reset work and leave the world unchanged | **PASS, with caveat** | `crates/omni-core/src/camera.rs`; projection tests `tests/render_camera.rs`; world-unchanged check in `render_occlusion.rs`. A real window was opened on both scenes and presented pixels were dumped: `docs/reports/screenshots/{spatial-test,courtyard}-{home,pan,zoom,reset}.png`. | `./target/release/omni-desktop assets/scenes/courtyard.json --input-script "wait 5; dump home.png; pan 12,0; dump pan.png; zoom 2; dump zoom.png; reset; dump reset.png; quit"` | **Not verified:** live keyboard and mouse-wheel input by a person (only `--input-script` was used). **No OS screenshot:** `screencapture -x` failed with "could not create image from display" (no Screen Recording permission for the agent). |
| A4 Scripted/controlled motion with 3D AABB collision; different heights not blocked in 2D | **PASS** | `crates/omni-core/src/simulation.rs` (fixed step, per-axis swept test that stops at contact), `collision.rs`; `tests/sim_motion.rs`: passing under a bridge deck, over a low wall, same-height walls block, touching faces, corner, separation, waypoint ends, determinism, plus the D1 regressions `fast_mover_does_not_tunnel_through_a_thin_wall` (up to MAX_SPEED 1000 u/s) and `fast_mover_reaches_the_wall_instead_of_stalling`. Demo: the courtyard visitor and the spatial-test cart in the goldens and dumps. | `cargo test -p omni-core --test sim_motion --locked` | No push-out for boxes authored overlapping (they are allowed to separate). Not a physics engine. |
| A5 Two JSON scenes on the same core: spatial test field and original courtyard | **PASS** | `assets/scenes/spatial-test.json` (21 entities), `assets/scenes/courtyard.json` (33), plus `bench-1000.json`; `crates/omni-scene/tests/scene_shared_core.rs` (no scene-name branches); frames `crates/omni-scene/tests/golden/`; screenshots above. | `./target/release/omni-desktop assets/scenes/spatial-test.json`; `… courtyard.json` | — |
| A6 Printable ASCII 0x20–0x7E, configurable character materials, limited palette | **PASS** | `crates/omni-core/src/material.rs` validation; `tests/render_material.rs`; scene glyph checks `crates/omni-scene/tests/scene_invalid.rs`; golden text has 0 bytes outside 0x20–0x7E (audit). Palette ≤ 256 colours per scene (10 in spatial-test). | `LC_ALL=C grep -c '[^ -~]' crates/omni-scene/tests/golden/*.txt` | Lighting is per-face material style. The fixed camera never shows `bottom` faces. |
| A7 Same scene, seed, camera and steps → identical characters and colours; headless | **PASS** | `crates/omni-scene/tests/e2e_frames.rs` (goldens at ticks 0 and 120, repeated-run equality for all three scenes); `sim_motion.rs` bit-identical state. Reviewer: CLI text and JSON byte-identical across runs A/B/C and fresh processes. t120 goldens now reproduce from the CLI with `--move 1,0,0`. | `./target/release/omni-cli render assets/scenes/spatial-test.json --steps 120 --move 1,0,0 \| cmp - crates/omni-scene/tests/golden/spatial-test-t120.txt` | Bit-identity across CPUs or OSes is not claimed. |
| A8 Bad sizes, numbers, materials or references give clear errors; no panic or huge allocation | **PASS** | `crates/omni-scene/tests/scene_invalid.rs`, `e2e_frames.rs::invalid_inputs_are_errors_not_panics`, `crates/omni-core/tests/sim_world.rs`, CLI/desktop arg tests. Audit: 27 hostile scenes, no panics, peak RSS ≤ 23 MiB. D2 fix: one frame is capped at `MAX_RAY_TESTS` = 20 M ray tests (`tests/e2e_render_budget.rs`). The audit's hang scene (`m26`) now fails with a clear error in 0.7 s instead of running more than 20 s. | `./target/release/omni-cli render <scene> --format text` | Scenes heavier than the budget render truncated (desktop warns) or fail (CLI). |
| A9 Reproducible release benchmark; core p95 ≤ 16.7 ms, full frame p95 ≤ 33.3 ms, RSS ≤ 256 MiB | **PASS on the protocol scene; measured limit outside it** | `docs/reports/performance.md`, raw samples `docs/reports/bench/`. bench-1000 at 160×90: core p95 **0.375 ms**, full window frame p95 **12.692 ms** (1760×1980 px window, 9 px font, `Poll`), peak RSS **167.0 MiB** (getrusage and `time -l`). Grid sweep 80×45 / 240×135: core p95 0.315 / 0.397 ms. CPU: desktop bench ≈95% of one core. The reviewer reproduced all figures within about 3%. | see performance.md "Reproduce" | **Measured limit:** a synthetic scene of 1 000 overlapping 80×80 boxes at zoom 3 gives core p95 **120.8 ms** and full frame p95 **135.1 ms**, which is FAIL. Cause: cost is linear in ray tests (~15 ns each; 8.05 M tests); no per-cell early-out or culling. The protocol scene at its worst zoom is 1.0 ms. Follow-up: tile depth early-out or a coarse grid (ADR 0002). Low-end hardware is not verified. |
| A10 README builds and runs both scenes; fmt, lint, tests, release build pass | **PASS** | `README.md` (build, checks, desktop, keys, `--input-script`, CLI render/JSON/`--move`, bench, example, layout, limits). Checks table above. | the four commands above; `cargo run -p omni-scene --example render_scene -- assets/scenes/courtyard.json 60` | CI workflow `.github/workflows/ci.yml` is manual-only and **has not run** (macOS runners on a private repo use paid minutes). |
| A11 Dated local commits verifiable; private GitHub remote holds the latest code | **PASS locally; BLOCKED (partial) for remote `main`** | `git log --format='%h %aI %cI %s'`: 17 commits, 2026-11-17 … 2026-12-03, one per day at 12:00:00Z, author date = committer date, linear, no merges (`docs/reports/execution-log.md`). Private repo https://github.com/RicardoMiles/omni-ascii-engine. `origin/integration` holds the full history. | `git ls-remote origin` | **BLOCKED:** Kiro Crew policy `git-publish-push-protected-branch-name` stops the agent from publishing `main`. The owner must run `git push -u origin main` from `/Users/puhonghan/Desktop/omni-ascii-engine`. No workaround was attempted. |
| A12 Dependency, font and asset sources and licences traceable; prototype status and unfinished bindings stated | **PASS** | `THIRD_PARTY_NOTICES.md` (217 crates from `cargo metadata --locked`, all permissive; JetBrains Mono OFL-1.1); `assets/fonts/SOURCE.md` (release URL, SHA-256 re-hashed by the audit), `assets/fonts/OFL.txt`; scenes are original. README "Prototype status and limits" and "Future C++ / Python access" (ADR 0004; no stub bindings). | `cargo metadata --format-version 1 --locked` | The full licence texts of the crates are not yet collected (use `cargo about` before a binary release). The engine's own licence is undecided. |

## Runnable entry points

```
cargo build --workspace --release --locked
./target/release/omni-desktop assets/scenes/spatial-test.json
./target/release/omni-desktop assets/scenes/courtyard.json
./target/release/omni-cli render assets/scenes/courtyard.json --steps 60 --format text
./target/release/omni-cli bench assets/scenes/bench-1000.json --grid 160x90
cargo run -p omni-scene --example render_scene -- assets/scenes/spatial-test.json
```

Character output of both scenes: `crates/omni-scene/tests/golden/spatial-test-t0.txt`,
`crates/omni-scene/tests/golden/courtyard-t0.txt` (with colour, id and depth layers in
`*.debug.json`). Window pixels: `docs/reports/screenshots/`.

## Not verified

- Live keyboard and mouse input by a person (A3).
- OS-level screenshot of the window (`screencapture` refused, no Screen Recording permission).
- Windows, Linux, and low-end hardware (A9, A10).
- The CI workflow on GitHub runners.

## Follow-up work (next phase, not started)

1. The owner publishes `main` to GitHub (A11).
2. Render culling for high depth complexity (tile depth early-out or a coarse grid) to fix the 120 ms synthetic case.
3. C ABI + C++ wrapper, then Python (ADR 0004). Free camera rotation (camera basis already derived from yaw/pitch).
4. Collect full third-party licence texts; decide the engine's own licence.
5. Verify on Windows, Linux and a low-end machine; have a person test live input.

## Review findings not acted on

- Audit N5 (zero-volume world accepted): kept; it is harmless and now documented in the README.
- Perf N4 (macOS "peak memory footprint" is lower than max RSS): kept max RSS as the conservative figure.
- All other blockers, should-fix items and nits from both reviews were addressed in #16 (README, notices, D1, D2, input caveat, CPU, worst case, t120 CLI input, frames cap, getrusage, span definitions, measured-commit note).
