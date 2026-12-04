# Execution log — visual quality prototype (round 2)

All times are actual UTC. Round-1 date slots are exhausted (see
`docs/reports/execution-log.md`); every round-2 commit uses the real current
time, no `GIT_*_DATE` overrides. Performance is NOT MEASURED by user decision.
Total acceptance: engine-delivery F1–F8; supervisor log:
`docs/reports/engine-delivery/supervisor-log.md`.

## Timeline
- 18:50 — Integrator session chat-17-1796323802 (claude-opus-5.5) started T0.
  Base `main` = `origin/main` = `52da712`. Read AGENTS, steering, specs,
  kickoff/handoff, core and scene sources.
- 18:5x–21:20 — Stalled: tool approval prompts expired unanswered (600 s each);
  nothing written. Reported `blocked` (reason approval). Not a code failure.
- 21:20 — Supervisor docs (engine-delivery spec, roadmap, updated steering)
  handed back to the integrator. Trust approval mode verified ~21:21–21:22.
- 21:22 — Prep pack reviewed (`git diff --check` clean) and committed.
- 21:23–21:31 (commit times 21:30:32–21:31:41) — T1/D1 freeze: core visual contracts, schema v2, omni-ffi C ABI
  skeleton, ADR 0005/0006, design.md ownership. Checks: `cargo fmt --all --
  --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`,
  `cargo test --workspace --locked` all green; `crates/omni-scene/tests/golden/`
  unchanged.

## Commits on main (real time)
| Commit | Summary |
|---|---|
| 7e0ad4e | docs: add engine-delivery spec, roadmap and round-2 steering |
| eae9393 | feat(core,scene): freeze round-2 visual contracts and scene schema v2 |
| 17ac85f | feat(ffi): add omni-ffi C ABI v1 skeleton |
| b87c278 | docs(reports): add supervisor log and reference visual-gap audit |
| 8729d39 | docs(spec): freeze round-2 design, ownership and D1 status |
| 5c7bcbe | fix(desktop): letterbox character grid instead of cropping; add --dump-sequence (cherry-pick of wt/vq-display bdbccd2; author time 21:24:44) |
| c1ee7c8 | docs(evidence): add V6 window-fit dumps, OS window capture and 10 s sequence sample (cherry-pick of af85d28) |
| 266ca1d | feat(core): freeze self-shadow rule for light occlusion |
| 310ab80 | docs(log): record round-2 freeze and display integration commits (D1 accepted here) |
| 24bc270 | build(desktop): add macOS app bundle with default scene and dense sequence video script (cherry-pick of wt/vq-display 78bd38f) |
| 5f7ffe6 | docs(evidence): add dense 600-frame V6 motion clips and stderr logs (cherry-pick of 624b80f) |

Display commits were integrated as a stage improvement per the supervisor's
V6 review; V6 and real input are still not PASS. After integration: fmt,
clippy -D warnings, 174 tests passed, release build OK (21:30–21:31 UTC).

## Workers
| Branch / worktree | Package | Status |
|---|---|---|
| wt/vq-display · .worktrees/vq-display | display (V6 fit/DPI, frame sequences) | running; bdbccd2 + af85d28 cleared for stage integration by supervisor |
| wt/vq-core | core-visual | to dispatch |
| wt/vq-content | content + rig + v2 loader + CLI | to dispatch |
| wt/ffi-cpp | omni-ffi bodies + bindings/cpp | to dispatch |
| wt/py | bindings/python (ctypes) | to dispatch |

## Serial integration (item it_3e1694f3)
Each merge: cherry-pick onto main (no merge commits), then `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`,
`cargo test --workspace --locked`, `cargo build --workspace --release --locked`.
- 21:36:11 (commit time) — wt/vq-display 78bd38f, 624b80f → 24bc270, 5f7ffe6; worker merge
  commit 5bbeb8e skipped. Checks green: 175 passed, 0 failed; release OK.
- 21:38:15–21:41:13 (commit times) — merged in order, checks green after each:
  - wt/ffi-cpp 3142e0c → f8a8669 (C ABI v1 bodies; 186 tests passed).
  - wt/py f880590 → 8ed5c81; against the real `target/release/libomni_ffi.dylib`
    2 Python tests failed on frame-text length (they assumed no newline after
    the last row; `to_text` writes one after every row). Fixed on main e7889ae
    (tests + ABI doc); worker made the same fix in b0a66e5 (README line taken in 94e6e11).
    Python: `python3 -m unittest discover -s bindings/python/tests` 31 run, 0 failed,
    1 skipped ("no scene with lights yet"); Python 3.12.8.
  - wt/vq-content 5e0623b → ee857ad (v2 loader, `load_path` in CLI/example,
    `WalkCycle::pose`, walk distance in simulation); 203 passed.
  - wt/vq-display 075420c, 9c33ac2 → 86365ee, 8a9f497 (desktop via `load_path`,
    bundle mirrors assets/, notes); worker merge 5bbeb8e skipped. 204 passed,
    release OK.
  - 94e6e11 supervisor `docs/reports/engine-delivery/binding-review-plan.md` (as-is).
- 21:41:21 — runnable entry smoke: `./target/release/omni-desktop
  assets/scenes/courtyard.json --dump-png .local/integ/smoke-courtyard.png` wrote
  frame 1 (1760x1980 px). Old courtyard content; not F2 evidence.
- Not yet: core-visual R2a (no commits on wt/vq-core at 21:41), C++ wrapper
  (bindings/cpp), lit v2 sample scene. F4/F5 not claimed.

## Supervisor-observed input (relayed by conductor chat-16, recorded 21:41 UTC)
Supervisor (Codex) drove the native .app showing courtyard through the real UI:
arrow-key pan, `=` zoom x2 and `R` reset observed working (PASS as observed).
Mouse wheel, window resize, Esc and continuous video: UNVERIFIED. The old
courtyard scene is not F2 evidence. Supervisor offline until 2026-12-04 08:00
London; integration continues unattended; no auto-submission; repo stays private.
- 21:41:5x (commit times in git log) — **R2a checkpoint**: wt/vq-core d6220a1 → 8cf7585
  (primitive spans, carve CSG, raycast, render via `visual_bounds`, flat per-part
  shade). Checks green: 217 passed, release OK, Python 31/0 fail/1 skip.
  v1 regression: courtyard `--dump-png` frame 1 is byte-identical before/after
  (`cmp` of .local/integ/smoke-courtyard.png vs smoke-r2a.png); golden dir unchanged.
  wt/py 26ae82f (real-run evidence docs) cherry-picked after it.
- 21:42:41 (commit time) — wt/py c946762 → d96acab (v2 uses+light fixture tests, lamp gap).
  Python unittest now 1 failure: lamp off/on frames identical because render has
  no light term before R2b. Kept as an honest pending test; must pass after R2b.
- 21:43:25 (commit time) — wt/ffi-cpp 8805af7 → 0b54ed5 (C header, RAII `omni::Engine`,
  example, C/C++ tests, `ffi_parity.rs`, `parity.sh`). Checks green: 218 passed.
  `bindings/cpp/build.sh` exit 0 (test_omni "14456 checks, 0 failures", c_smoke OK);
  `bindings/cpp/parity.sh assets/scenes/spatial-test.json 4 30 <dir>` → "RESULT: all
  frames identical" (cells byte-compared, Rust vs C++). Logs in .local/integ/cpp/.
  A v2 parity run on the desktop lantern fixture with object 4 failed with
  UnknownObject: integrator argument error (fixture has no controlled entity).
  Bar run on a v2 character+light scene waits for content + R2b.
- 21:45:09–21:48:41 (commit times) — wt/py e074214, f1e4830 → dce24f1, 29b41c1;
  wt/ffi-cpp 22817e2, 8f989c3, 0a7b61c → 326ba32, e5eec1e, f492054. Each batch: fmt,
  clippy, 218 Rust tests, release green; Python 1 pending lamp failure (pre-R2b).
- 21:49:09 / 21:50:32 (commit times) — **R2b**: wt/vq-core 7d18d00 → 857478a
  (irradiance, shadows, `occluded`, `ProcMaterial::shade`); probes 3f19cc4 → e6e1544.
  Checks green: 227 Rust tests, release OK, Python unittest all OK (lamp test now
  passes). v1 courtyard `--dump-png` still byte-identical to the pre-R2a smoke.
- 21:51–21:52 — parity rerun after R2b with `bindings/cpp/parity.sh <scene> <out> 60`:
  spatial-test (v1) and desktop lantern fixture (v2, `uses` + light) → "RESULT: all
  frames identical" (Rust vs C++, every cell); lantern lamp-off vs lamp-on now differs
  (4 cells; the fixture is tiny). `bindings/python/parity3.sh` still calls parity.sh with
  the old argument order (scene object steps out) and fails: Python-side bug for wt/py.
  Stray `0/` and `4/` dirs at the repo root were my own earlier wrong-order parity.sh
  outputs (80 files, all written after 21:49); removed.
- 21:51:55 (commit time) — wt/py 813206a → b10f863 (parity3.sh fixed to the new
  parity.sh arguments). Checks green (227 Rust, Python all OK). Rerun on main:
  `bindings/python/parity3.sh assets/scenes/spatial-test.json <out> 60` → "all 15 files
  identical in Rust, C++ and Python"; same on the v2 lantern fixture → "all 21 files
  identical" (lamp off/on differ in cell colours). Logs .local/integ/p3-*.log.
- 21:53:35 (commit times) — wt/vq-content 0868d4b, d600993 and wt/py 814e293 →
  a004d4d, 9d5d357, 3c98384 (original asset libraries, lantern-lane + lamp variants,
  hill-corner, CLI sequence export). Checks green: 232 Rust tests, release OK, Python OK.
- 21:54–21:55 — desktop dumps of lantern-lane, lamp-off and hill-corner at frame 120
  viewed; window run with scripted pan/zoom/reset exit 0; parity3 on lantern-lane
  "all 21 files identical in Rust, C++ and Python".
- 21:56 — annotated tag `demo-vq-1` on 3c983847cc32c1eaa139057490f38836befee8f9
  (D6). Index and observed gaps: docs/reports/engine-delivery/demo-index.md. Not pushed.

## R3 integration (item it_b3fe362a)
- 22:06:39 (commit time) — wt/vq-content d687ca5 → 157fdae (lighting/material/camera
  tuning on R2b frames). 232 Rust tests, release, Python green.
- 22:13:41 (commit times) — wt/vq-core2 0a7c745, caac25f → 9e7e242, 149af0b (0.1-unit
  bulb shadows, exp tone curve, warm fg/bg spill, calmer ground; r3 probes).
  236 Rust tests, release, Python OK; v1 courtyard frame-1 PNG byte-identical to the
  pre-R2a smoke; golden dir unchanged.
- 22:15 — viewed lantern-lane frame 120 at 149af0b: much brighter than demo-vq-1,
  warm spill visible on path/ground around lamps and windows, red-coated walker
  readable near the door lamp; ground now reads mid-green and bright, so the
  cold-dark mood of the reference is weaker (content retune pending).
- 22:22:46 (commit time) — wt/py 1352e7c → 62185cf (final 3-language parity evidence at 4581635).
- 22:27:27 (commit time) — wt/vq-content ff6c925 → 65a8108 (darker, colder lighting
  for the core2 tone curve). 236 Rust tests, release, Python green; v1 courtyard PNG
  byte-identical. Viewed lantern-lane frame 120.
- 22:30:58 (tagger date) — annotated tag `demo-vq-2` → 65a8108. demo-vq-1 unchanged.
- 22:31:14–22:35:05 (file times) — R3 evidence rendered on 65a8108 with
  `docs/reports/engine-delivery/r3-evidence/make_evidence.py`; viewed full views,
  lamp off, hill-corner, house and character close-ups and both contact sheets.
- 22:36 — remote read: `git status -sb` "main...origin/main [ahead 46]";
  `git ls-remote origin`: main and integration at 52da712, no tags.
- 22:36–22:41 — at 65a8108: `bindings/cpp/build.sh` exit 0 (14460 checks, 0 failures);
  parity3 lantern-lane 21/21, hill-corner 21/21, spatial-test 15/15 identical;
  Python unittest 33 OK (`docs/reports/engine-delivery/r3-evidence/bindings-65a8108/`).
- 22:42:30–22:43:05 — final four checks: `cargo fmt --all -- --check` OK,
  `cargo clippy --workspace --all-targets --locked -- -D warnings` OK,
  `cargo test --workspace --locked` 236 passed 0 failed,
  `cargo build --workspace --release --locked` OK.
- acceptance: `docs/reports/engine-delivery/acceptance.md` (F1–F8) and
  `docs/reports/visual-quality-prototype/acceptance.md` (V1–V9) committed next.
- 22:46:10–22:46:20 — main pushed to origin as non-main branch `delivery/demo-vq-2`
  together with tags demo-vq-1 and demo-vq-2 (exit 0, no force). 22:46:50 ls-remote:
  delivery/demo-vq-2 at b4c9b79, both tags present, origin main still 52da712.
  Exact command and output: `docs/reports/engine-delivery/remote-status.md`.
  Acceptance F8 facts updated; status label unchanged pending the independent review.

### R5 (engine-delivery), integrator chat-17 — real UTC times
- 23:47:24 (commit time) — core3 merged as 7bc4a2f + eb29cea.
- 00:28:15 (commit time) — content2 merged as e1c13b9. 243 Rust tests passed; v1 courtyard PNG byte-identical.
- 00:35–00:49 (file times) — R5 evidence rendered on e1c13b9 with
  `docs/reports/engine-delivery/r5-evidence/make_evidence.py` (one camera step per frame) and the
  named views; consecutive-frame tiles built from the raw sequence frames.
- 00:50–01:07 — integrator opened the full views, lamp-off, six named close-ups, the three
  consecutive tiles and both contact sheets, plus demo-vq-2's full view and character close-up
  for comparison (`r5-evidence/README.md`).
- 01:03:59 — at e1c13b9: `bindings/cpp/build.sh` exit 0 (14460 checks, 0 failures); parity3
  identical on hill-corner, lantern-lane, -lamp-off, -lamp-blocked, the v2-uses fixture (21/21 each)
  and spatial-test (15/15); hill-corner set_input on the lamplighter changes 1875 cells (closes
  R4 F6-1); Python unittest 33 OK (`r5-evidence/bindings-e1c13b9/`).
- 01:07:55 (tagger date) — annotated tag `demo-vq-3` → e1c13b9. demo-vq-1 and demo-vq-2 unchanged.

### R7 (engine-delivery), integrator chat-17 — real UTC times
- 01:36:43 — item start. 01f5bc1 R6 review copied; 0d74735 R6-5/R6-6 report fixes.
- 02:18:27 (commit time) — content3 2e320b7 merged as e2489f1; 243 passed; v1 PNG identical.
- 02:25:14 / 02:31:24 — core4 ae3ed52, 6bf2892 merged as 83789f0, 19ad5f6. fmt, clippy OK;
  247 passed, 0 failed, 1 ignored; release OK; Python OK; v1 courtyard PNG identical.
- 02:35:48 — at 19ad5f6: C++ build.sh exit 0 (14460 checks, 0 failures); parity3 identical on six scenes;
  Python 33 OK (`r7-evidence/bindings-19ad5f6/run.txt`). set_input alone on hill-corner: 518 cells.
- 02:48:41–03:08:40 — R7 evidence rendered; tile step rerun after an ffmpeg option fix.
- 03:08–03:10 — opened full lantern-lane, house, character, lamplighter, square, pan-y and zoom-in tiles.
- 03:09:53 (tagger date) — annotated tag `demo-vq-4` → 19ad5f6.

### R9 (engine-delivery), integrator chat-17 — real UTC times
- 03:41:57 — item start. 03:42:15 f5cf85d R8 review copied; 03:43:32 b528f29 R8-4/R8-5/R8-1 report fixes.
- 04:16:18 (commit time) — content4 c93f274 merged as ec95aab; lamp-off test edit checked (not weaker).
- 04:25:34 (commit time) — core5 merged as 74a202f, 16fd8c9. fmt, clippy OK; 249 passed, 0 failed,
  1 ignored; release OK; Python OK; v1 courtyard PNG identical.
- 04:29:49 — at 16fd8c9: C++ build.sh exit 0 (14460 checks, 0 failures); parity3 identical on six scenes;
  Python 33 OK (`r9-evidence/bindings-16fd8c9/run.txt`). set_input alone on hill-corner: 332 cells.
- 04:43–05:01 (file times) — R9 evidence rendered with `r9-evidence/make_evidence.py`, one run, no errors.
- 04:45–05:09 — opened both full stills, R7 full-hill-corner, all nine named views and all six consecutive tiles.
- 05:09:33 (tagger date) — annotated tag `demo-vq-5` (8f7040e) → 16fd8c9. demo-vq-1..4 unchanged.

### R11 (engine-delivery), integrator chat-17 — real UTC times
- 06:36:06–06:36:42 (commit times) — eb2978a R10 review copied; 9686cf1 `--light <index|id>` in the
  parity scripts and lamp-off test asserts (R10-5, R10-6); 3b40ec2 R10-4 report fixes and open F2 gaps.
  Checks at 9686cf1: fmt, clippy OK; 249 passed, 0 failed, 1 ignored; release OK; Python 34 OK.
- 06:15–06:35 — parity at 9686cf1 incl. `--light` runs (`r11-evidence/bindings-9686cf1/`).
- 06:52:09 (commit time) — content5 45148df merged as c00234c.
- 06:56:12–07:17:24 — at c00234c: parity3 identical on six default scenes and three `--light` runs;
  C++ build.sh 14460 checks, 0 failures in each (`r11-evidence/bindings-c00234c/run.txt`).
  set_input alone on hill-corner: 503 cells.
- 07:18:21–07:39:51 — R11 evidence rendered with `r11-evidence/make_evidence.py`, one run, exit 0.
- 07:40–07:51 — opened both full stills, all nine named views and all six consecutive tiles.
- 07:47:06 — checks at c00234c: fmt, clippy OK; 249 passed, 0 failed, 1 ignored; release OK;
  Python 34 OK; v1 courtyard PNG identical.
- 07:52:08 (tagger date) — annotated tag `demo-vq-6` (c9dead7) → c00234c. demo-vq-1..5 unchanged.
- 07:54 — F7 coat and thin-part numbers on c00234c with the R10 review scripts (walker entity 60, door lamp 25).

### R12 (engine-delivery), integrator chat-17 — real UTC times
- 08:12:05 — item start. 08:13:32 42f1eba supervisor morning review committed as written (logs force-added; `*.log` is ignored).
- 08:16–08:26 — Python 3.9 example fix and `test_example.py` (fails on 3.9.6 before, passes after); frozen-library
  `build.sh`/`parity3.sh`; parity with both `target/release` libraries removed still identical.
- 08:31:42–08:53:42 — parity at 42f1eba on the frozen library: nine runs identical.
- 08:57:08 — 5e90c4e coordination docs (supervisor handover); fc78ebe bindings fix.
- 08:57:52 (commit time) — display2 merged as a3b1b3f, 242f833, 39eec66; 250 passed.
- 09:01:52 (commit time) — content6 2b1359d merged as fd8cc59; fmt, clippy OK; 250 passed, 1 ignored; release OK;
  Python 35 OK; v1 courtyard PNG identical. 09:12:05–09:36:14 parity on fd8cc59: nine runs identical.
- 09:37:06 — `scripts/bundle-macos.sh` at fd8cc59 (superseded by the cd76aa5 bundle).
- 09:47:00 / 09:47:12 (commit times) — content8 merged as af5aead (d80523f) + cd76aa5 (2ea5368); the 889a193 merge
  of content6 was not replayed (content6 already on main; assets tree equal to 889a193 after af5aead). fmt, clippy OK;
  250 passed, 1 ignored; release OK; Python OK; v1 PNG identical.
- 09:52:13 — parity at cd76aa5 on the frozen library, nine runs plus case-b-static.
- 10:12:22 (commit time) — core6 977dde7, b30b8dc merged as 0101a8c, 77dbb2c; fmt, clippy OK; 255 passed, 0 failed,
  1 ignored; release OK; Python OK; v1 courtyard PNG identical.
- 10:26 — `.app` built at 77dbb2c (bundle id dev.omni-ascii-engine.hill-corner.g77dbb2c).
- 10:26:55–10:55:35 — parity at 77dbb2c, frozen library: ten runs identical incl. case-b-static.
- 10:27–10:37 — named views and case-b still rendered; opened lantern-lane full and character, hill-corner full.
- 10:56:13 (tagger date) — annotated tag `demo-vq-7` (33c4786) → 77dbb2c. demo-vq-1..6 unchanged.
