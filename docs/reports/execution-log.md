# Execution log

Commit dates are the user-assigned slots from AGENTS.md (slot N = 2026-11-17 + N−1 days,
12:00:00 +00:00). They do not mean the work happened on that day. "Actual UTC" is when
the work and its verification really ran. Host: Apple M2 Pro, 16 GiB, macOS 26.6,
rustc 1.95.0.

| # | Assigned date | Actual UTC (work → verify) | Subject |
|---|---|---|---|
| 1 | 2026-11-17 | 2026-12-03 05:13–05:16 | docs: add Kiro Crew preparation pack for native character prototype |
| 2 | 2026-11-18 | 2026-12-03 05:16–05:20 | docs(design): add prototype design and ADRs 0001-0004 |
| 3 | 2026-11-19 | 2026-12-03 05:20–05:26 | build: add Cargo workspace and freeze core and scene interfaces |
| 4 | 2026-11-20 | 2026-12-03 05:29 → 05:34 (worker W2 9f44aa0) | feat(core): add world occupancy grid and validation tests |
| 5 | 2026-11-21 | 2026-12-03 05:32 → 05:34 (worker W2 9720f91) | feat(core): add fixed-step motion and 3D AABB collision |
| 6 | 2026-11-22 | 2026-12-03 05:29 → 05:38 (worker W1 0b867fa) | feat(core): implement orthographic cell rays and inverse projection |
| 7 | 2026-11-23 | 2026-12-03 05:30 → 05:38 (worker W1 a92749f) | feat(core): export character frames as text |
| 8 | 2026-11-24 | 2026-12-03 05:36 → 05:38 (worker W1 0ce9202) | feat(core): decide per-cell visibility by 3D ray depth |
| 9 | 2026-11-25 | 2026-12-03 05:37 → 05:38 (worker W1 390566a) | feat(core): shade cells by entered face through character materials |
| 10 | 2026-11-26 | 2026-12-03 05:31 → 05:38 (worker W3 f77c480) | feat(scene): implement scene format v1 loading and spatial test field |
| 11 | 2026-11-27 | 2026-12-03 05:33 → 05:42 (worker W4 b8ab4cd) | feat(desktop): add winit window with pre-baked glyph tile cache |
| 12 | 2026-11-28 | 2026-12-03 05:40 → 05:42 (worker W4 decd4d8) | feat(frontends): add pan/zoom/reset input and headless CLI |
| 13 | 2026-11-29 | 2026-12-03 05:33 → 05:42 (worker W3 e0ca2fa) | feat(scene): add courtyard scene and seeded bench-1000 scene |
| 14 | 2026-11-30 | 2026-12-03 05:35 → 05:46 | test(e2e): add golden frame regression, window dumps and API example |
| 15 | 2026-12-01 | 2026-12-03 05:45 → 05:50 | docs(perf): add release benchmark report with raw samples |
| 16 | 2026-12-02 | 2026-12-03 05:48 → 06:10 | fix: stop fast movers at contact and cap render work; add docs and notices |
| 17 | 2026-12-03 | 2026-12-03 06:04 → 06:08 | docs(acceptance): add acceptance report and finalize execution log |

## Slot plan (17 slots)
1 prep pack · 2 design+ADR · 3 workspace + frozen API · 4 world/occupancy (W2) ·
5 motion+collision (W2) · 6 camera projection (W1) · 7 frame+export (W1) ·
8 visibility/occlusion (W1) · 9 material/shading (W1) · 10 scene format + spatial
test field (W3) · 11 window+glyphs (W4) · 12 pan/zoom/reset + headless CLI (W4) ·
13 courtyard + bench-1000 scenes (W3) · 14 end-to-end regression, invalid input,
example (integrator) · 15 bench + fixes · 16 docs, licences, CI, FFI notes ·
17 acceptance report + execution log.

Rules: slots 15–17 are held for bench fixes, docs/licences, and acceptance. A fix
found before 12:00 UTC real time is folded into the next pending slice rather than
committed with a real timestamp (a real-time commit before 12:00 would sort before
slot 17). Overflow beyond 17 commits uses real time only after 12:00 UTC. Worker
branches use real time; the integrator cherry-picks each planned slice with
`git cherry-pick -n` + dated commit, so history stays linear with no merge commits.

## Remote
- 2026-12-03 05:17 UTC: `gh repo create omni-ascii-engine --private` created
  https://github.com/RicardoMiles/omni-ascii-engine; `origin` set.
- Publishing the `main` branch is blocked by Kiro Crew policy
  `git-publish-push-protected-branch-name` (not a GitHub auth failure). Per the
  conductor ruling, the same history is published to branch `integration` on origin.
  Remote `main` needs the person's own push of local `main` to `origin`, run from
  `/Users/puhonghan/Desktop/omni-ascii-engine`.

## Integration notes (R3)
- Slots 4–13 are worker commits (real-time commits on `wt/*` branches, times above are the
  worker commit times → integration time) applied with `git cherry-pick -n` and a dated
  commit carrying the worker's message; no merge commits. After each slice the integrator
  ran `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`
  and `cargo test --workspace --locked` (logs `.local/checks/slotN.txt`, not committed). Those
  runs included two uncommitted integrator edits (omni-scene dev-dependency and example
  entry), which only add a test dependency and an example; the full state is checked at #14.
- After each slot group the history was published to `origin/integration`.
- Window evidence 2026-12-03 05:43 UTC: the real winit window opened on both scenes;
  pixels came from `--dump-png`/`dump` in `--input-script`. `screencapture -x` failed with
  "could not create image from display" (no Screen Recording permission for this agent).
  Real keyboard input was not exercised by a person.

## Final pass (R4)
- Two independent read-only reviews ran on `62cec99`: an A1–A12 audit and a performance and
  determinism reproduction. The integrator fixed audit D1 (collision tunnelling and stall) and D2
  (unbounded render work), plus the README and notices blockers, the perf should-fix items and most
  nits, all in slot #16. Benchmarks were re-measured on the #16 code.
- 17 commits used all 17 date slots; no overflow commits with real time were needed.
- Remote: `origin/integration` was published after each slot group. Remote `main` is still
  BLOCKED by Crew policy and needs the owner's own push.

## Date check before #17 (`git log --reverse --format='%h %aI %cI %s'`)
```
37ba30c 2026-11-17T12:00:00Z 2026-11-17T12:00:00Z docs: add Kiro Crew preparation pack for native character prototype
d20bb43 2026-11-18T12:00:00Z 2026-11-18T12:00:00Z docs(design): add prototype design and ADRs 0001-0004
d75c0c9 2026-11-19T12:00:00Z 2026-11-19T12:00:00Z build: add Cargo workspace and freeze core and scene interfaces
39ee85b 2026-11-20T12:00:00Z 2026-11-20T12:00:00Z feat(core): add world occupancy grid and validation tests
970c168 2026-11-21T12:00:00Z 2026-11-21T12:00:00Z feat(core): add fixed-step motion and 3D AABB collision
39d4578 2026-11-22T12:00:00Z 2026-11-22T12:00:00Z feat(core): implement orthographic cell rays and inverse projection
41d2b58 2026-11-23T12:00:00Z 2026-11-23T12:00:00Z feat(core): export character frames as text
a8f76ee 2026-11-24T12:00:00Z 2026-11-24T12:00:00Z feat(core): decide per-cell visibility by 3D ray depth
b66fd2d 2026-11-25T12:00:00Z 2026-11-25T12:00:00Z feat(core): shade cells by entered face through character materials
44d124e 2026-11-26T12:00:00Z 2026-11-26T12:00:00Z feat(scene): implement scene format v1 loading and spatial test field
7a7695d 2026-11-27T12:00:00Z 2026-11-27T12:00:00Z feat(desktop): add winit window with pre-baked glyph tile cache
4e7ba98 2026-11-28T12:00:00Z 2026-11-28T12:00:00Z feat(frontends): add pan/zoom/reset input and headless CLI
7dfb168 2026-11-29T12:00:00Z 2026-11-29T12:00:00Z feat(scene): add courtyard scene and seeded bench-1000 scene
1042c3f 2026-11-30T12:00:00Z 2026-11-30T12:00:00Z test(e2e): add golden frame regression, window dumps and API example
62cec99 2026-12-01T12:00:00Z 2026-12-01T12:00:00Z docs(perf): add release benchmark report with raw samples
7d5f15d 2026-12-02T12:00:00Z 2026-12-02T12:00:00Z fix: stop fast movers at contact and cap render work; add docs and notices
```
Slot #17 (this commit) is dated 2026-12-03T12:00:00+00:00; check it with the same command.
