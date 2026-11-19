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
