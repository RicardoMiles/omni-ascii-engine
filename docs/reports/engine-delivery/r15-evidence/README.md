# R15 evidence — content11 merged, desktop pose replay

Integrator chat-17, 2026-12-04 from 18:55 UTC, macOS arm64, model auto (owner override).
Performance NOT MEASURED.

## Commits on main after b17badb
| Commit | What |
|---|---|
| aee4937, fbca06d, a2c5df8 | owner docs (steering, specs/tasks/ROADMAP, supervisor afternoon report), committed unchanged |
| 1b968cd | visual-gap.md (demo-vq-8 section, core6/core7 wording), Case B spec status |
| 41baa32 | `omni-desktop --pose-script` (`crates/omni-desktop/src/pose.rs`), `scripts/bundle-macos.sh --pose-script` |
| f6cc67b | content11 (07e20cc): coat glyph fields broken up, figure volume; assets only |

## Desktop pose replay (R14-4)
`omni-desktop <scene> --pose-script <omni-pose-targets 1 file>` sets each step's targets through
`Simulation::set_pose_target` before that step (window, `--dump-png`, `--dump-sequence`). It checks
before the first frame that every object named is a driven entity. At the end of the script the
scene reloads and the script restarts; the camera is kept. A bundle built with
`--pose-script FILE` stores it as `default.targets` and replays it on a no-argument launch.
- Check on the headless path (`.local/integ/r15/cmp_desk.py`): `--dump-sequence` frames at ticks
  1, 61, 121, 181, 241 of case-b-drive equal the `case_b_follow --replay` cell dumps glyph for glyph
  (0 differing glyphs of 92160 per frame); frame 1 and frame 1201 (after the restart) are byte-identical.
- Tests: parsing and limits, non-driven and unknown objects, restart (`view.rs`, `pose.rs`), and a
  headless drive of case-b-drive (`tests/desktop_args.rs`). clippy OK, 49 desktop tests pass.
- Not checked: a window on screen, OS key and mouse input, the restart seen live.

## content11 on main: Case A rerendered
`render.py … 121` for hill-corner and lantern-lane into `out/` (per-view JSON moved to
`.local/integ/r15-views-json/`). Opened: hill-corner `full`, lantern-lane `character-f90`.
- Figures now use mixed glyph groups (`x s X / ( ) e`) in place of one bracket field; legs, coat and
  head read as separate parts. In `character-f90` the lamp post still runs down through the walker,
  and the face is still flat (content's note: next scene round).
- Median luma against demo-vq-8 (`luma-r14-vs-r15.txt`): within ±3 in every view
  (hill-corner full 17.9 → 18.1, lantern-lane full 18.4 → 18.6, character 43.2 → 40.3).
- Content's own numbers (not rechecked here): largest same-glyph figure patch at default zoom
  45/48/72 → 15/17/17 cells, close-ups 146/232 → 51/66; Case B byte-identical.
- **Known regression (content11):** wanderer frame-to-frame glyph churn 19 % → 27 %.
  Content12 targets it.
