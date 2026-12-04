# Release note — demo-vq-9 (tonight's stable build), 2026-12-04

Integrator chat-17. Scope: `.kiro/steering/release-validation.md`. This is tonight's stable build, not an
F1–F8 pass. Character fine detail is DEFERRED by the user; long-term F2 stays FAIL. Performance NOT MEASURED.

## Build identity
- Final source: code, assets and scripts equal commit `cd74c7f8dc6fe8154655d7cd73fd968e03b9b9e2` (checked: `git diff cd74c7f HEAD -- crates assets scripts` is empty). Commits after it are docs only. The tag points at the commit that adds this note.
- On top of demo-vq-8 (ee41f6f): desktop `--pose-script` (41baa32), content11 (f6cc67b), caseb2 (bcee2b0), content12 (0d078d5, chosen by the user: "就用新版"). core8 is REVERTED (efa1ac3): too slow for a real window; its flicker gain is not counted.
- Platform: macOS 26.6 arm64, Apple M2 Pro, rustc 1.95.0, Apple clang 21.0.0, Python 3.9.6 / 3.12.8.

## Apps (built 20:41 UTC at cd74c7f; `scripts/bundle-macos.sh`; `codesign --verify --deep --strict` OK)
| App | Bundle id | Executable sha256 |
|---|---|---|
| `/Users/puhonghan/Desktop/omni-ascii-engine/target/macos/Omni hill-corner cd74c7f.app` | `dev.omni-ascii-engine.hill-corner.gcd74c7f` | `0a654cc979e2877a904cb6fd3c975b7aff4df8ac01e83fbc80ab29726c8f83a9` |
| `/Users/puhonghan/Desktop/omni-ascii-engine/target/macos/Omni lantern-lane cd74c7f.app` | `dev.omni-ascii-engine.lantern-lane.gcd74c7f` | `32e0d9518844b529f9d0c8a90bdf762cbaf67492756c026e33d4c73b22fdbdad` |
| `/Users/puhonghan/Desktop/omni-ascii-engine/target/macos/Omni case-b-drive cd74c7f.app` (replays the drive, `--pose-script`) | `dev.omni-ascii-engine.case-b-drive.gcd74c7f` | `f2c8e1e2ae722526ea327616e11fd20b391a29bd9906555e12782a019ca4c570` |

## Tonight's stable build: result per item
| Item | Status | Evidence |
|---|---|---|
| fmt, clippy `-D warnings`, workspace tests, release build | **PASS** (285 passed, 0 failed, 1 ignored; Python 41 OK) once, on the cd74c7f tree | `r15-evidence/freeze/checks-final.txt` (run 20:42–20:52 UTC) |
| Three-language per-cell match, moving Case B with car lamps | **PASS**: case-b-drive, 1200 steps, 69 files identical in Rust, C++, Python (size, glyph, fg, bg, object, depth every 60 steps, lamp move, error cases, close) | `r15-evidence/freeze/replay-case-b-drive/replay3-result.txt` |
| Three-language per-cell match, Case A | **PASS** hill-corner (21 files identical). lantern-lane and the lamps-off replay were stopped at 21:10: **NOT DONE** | `r15-evidence/freeze/parity-hill-corner/parity3-result.txt` |
| Desktop pose replay vs the Rust replay | PASS on the headless path (0 glyph differences at ticks 1, 61, 121, 181, 241; restart frame equal to frame 1); the apps use the same code | `r15-evidence/README.md` |
| Continuous video Case B (turn, follow, moving lamps, restart seam) | **SEEN as 6 stills of the mp4, not played end to end**: `r15-evidence/video/caseb-drive.mp4`, 630 frames, ticks 1–1259 every 2nd, 30 fps, 21.0 s = about real time at 60 steps/s, 1440×1536. Both cars stay in frame, beam pools move, restart seam shows the start pose. Flicker not judged; no "no flicker" claim | `r15-evidence/video/caseb-sheet.png` |
| Continuous video Case A walk (lantern-lane, 600 frames) | **NOT DONE** (stopped; about half the frames were written; no mp4) | `.local/integ/r15/video/lane` |
| Same-view comparison with demo-vq-8 | Case B: done on stills and the sheet. Case A: only content11 views rendered (not content12); content12 close-up **UNVERIFIED** against demo-vq-8 | below |
| Real window (supervisor, CUA, about 20:58–20:59 UTC, Case B app cd74c7f) | live motion **SEEN** (both cars change position and heading, beams move over time); Esc quit **SEEN**; flicker-free and the full replay loop **NOT shown, not PASS**; resize **UNVERIFIED**; R reset **UNVERIFIED** (R did not bring back the full scene). A large black area was seen after a window-resize attempt; cause and whether the resize worked are not confirmed | supervisor report |
| Real window, lantern-lane app cd74c7f (supervisor, this round) | **SEEN:** Left pans the view; minus zooms out; R brings back the zoomed-in default view; the figure moves between screenshots; Escape quits (the app left the inventory). **UNVERIFIED:** wheel, resize, continuous flicker-free. Not a full PASS | supervisor report |
| Real input, hill-corner app cd74c7f | **UNVERIFIED** | — |
| Case B mp4 provenance | exported from a script replay (`--pose-script` frames, ffmpeg). Supervisor ffprobe: 630 frames, 30 fps, 1440×1536, 21 s. It does not prove real-time 30 fps | `r15-evidence/video/caseb-drive.mp4` |
| Real Kiro UI screen recording | **none** (none made) | — |
| Final code and assets = cd74c7f? | **Yes.** `git diff --stat cd74c7f..main -- crates assets bindings scripts` is empty; only docs changed after it | — |

## Same-view comparison with demo-vq-8 (outline / material / composition / light / motion)
| | Better | Worse or unchanged |
|---|---|---|
| Case B outline | car parts thickened; cars read with mixed glyph groups (caseb2) | rear views still boxy |
| Case B composition | camera 480×256, zoom 17.5; car margin 3 → 7 cells; the leader no longer leaves the frame; lamp posts added | frame still mostly dark ground |
| Case B light | beam pools larger and visible in the mp4 sheet | beam-edge flicker (R14-7) open |
| Case B motion | left-turn A-B-A flicker mean 20.3 → 1.8 (caseb2's number, not rechecked); the drive plays in the desktop app | static-background A-B-A unresolved |
| Case A material | coats use mixed glyph groups (content11/12); walker churn 27.4 % → 18.9 % (content's number) | **regression:** largest same-glyph patch 66 → 105 (close-up), hill-corner 17 → 21/22 |
| Case A light | luma within ±3 of demo-vq-8 (content11 views) | roofs not done; lamp post still crosses the walker in `character-f90` |
| Case A outline | hands, knees, leg gap, hair, cheeks (content12) | faces still flat; f90 → f60 only picks an unoccluded moment, occlusion over the run is not fixed |

## Verdict
Better than demo-vq-8 overall, mainly in Case B (frame, cars, lights, playback in the app); Case A is mixed. Known regression named above.
Long-term F1–F8: unchanged; F2 FAIL; F3/F7 real input UNVERIFIED. No contest entry.

## Filming notes
- Launch the Case B app and do not resize its window. Film at the default window size.
- Case A apps: pan and zoom only. Do not film character control or reset on them.
- Loop timing of the Case B drive in a real window is unmeasured: 1200 simulation steps is not a measured wall-clock time. Do not promise a loop length.
- Known gaps: the black area seen after a window-resize attempt (cause not confirmed); `R` did not bring back the full scene in the Case B app.
