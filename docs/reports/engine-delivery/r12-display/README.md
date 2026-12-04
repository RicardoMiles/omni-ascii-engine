# R12 display: bundle identity and UI-automation attach

Branch `wt/vq-display2` from main `ca23d68`. Machine: Apple M2 Pro, macOS 26.6.
Recorded 2026-12-04 08:12–08:30 UTC. No performance measurement was made.

## What the supervisor saw

From `docs/reports/engine-delivery/morning-2026-12-04/README.md`:
1. Automation picked the old courtyard bundle, because every build used the same
   bundle id `dev.omni-ascii-engine.desktop`.
2. Attaching to the new hill-corner bundle timed out while the process ran, and so
   did a renamed, re-signed copy.

## Causes found and fixes

| Problem | Cause | Fix (commit) |
|---|---|---|
| Wrong app picked | One fixed bundle id and name for every build | `scripts/bundle-macos.sh --bundle-id ID --name NAME`. The default id is `dev.omni-ascii-engine.<scene>.g<short sha>[-dirty]`, the default name `Omni <scene> <sha>`, and each build is registered with `lsregister -f` (`cd1fe2f`, `c3e4f89`) |
| Attach timeout (likely) | v2 scenes keep the main thread busy for about 0.5 s per frame (a one-off headless check: 10 frames of hill-corner took 5.1 s, lantern-lane 4.7 s, courtyard 0.4 s). `about_to_wait` asked for the next redraw at once, so the run loop almost never idled to answer input or accessibility queries | `clock::next_redraw`: the next frame waits at least as long as the last frame was busy, so the main thread is idle at least half the time. Unit test `slow_frames_leave_the_main_thread_idle` (`cd1fe2f`) |
| Window maybe not in front | No explicit focus | `window.focus_window()` right after the window is created (`cd1fe2f`) |

Info.plist checked and set: `CFBundlePackageType=APPL`, `CFBundleExecutable=omni-desktop`
(the real arm64 Mach-O, no wrapper), `NSPrincipalClass=NSApplication`,
`LSUIElement=false`, `LSBackgroundOnly=false`, `NSHighResolutionCapable=true`. These
were already right before, except the two `LS*` keys, which were absent (absent means
false). They are now explicit. The bundle is ad-hoc signed with
`--identifier <bundle id>`, then checked with `codesign --verify --strict`.

A side effect: on slow scenes the simulation runs slower than real time (at most 5
steps per frame, the backlog dropped as before). Scripted and `--dump-sequence` runs
still take one step per frame, so they are unchanged.

## Bundles built (not committed)

```
CARGO_TARGET_DIR=$PWD/.local/target scripts/bundle-macos.sh assets/scenes/hill-corner.json
CARGO_TARGET_DIR=$PWD/.local/target scripts/bundle-macos.sh assets/scenes/lantern-lane.json
```

| Scene | Bundle id | Path |
|---|---|---|
| hill-corner | `dev.omni-ascii-engine.hill-corner.gc3e4f89` | `.worktrees/vq-display2/.local/target/macos/Omni hill-corner c3e4f89.app` |
| lantern-lane | `dev.omni-ascii-engine.lantern-lane.gc3e4f89` | `.worktrees/vq-display2/.local/target/macos/Omni lantern-lane c3e4f89.app` |

Rebuilding from a later commit gives a new id, so older bundles cannot be picked
by mistake. The older shared-id bundles in other worktrees were not touched. A
person can unregister them with
`lsregister -u "<path>/Omni ASCII Engine.app"` if they still confuse tools.

## Self-check (no desktop pixels kept)

Each app was launched from `cd /tmp` with `open -b <bundle id>`. After 6 s it was
probed with `osascript -l JavaScript docs/reports/engine-delivery/r12-display/probe.js <pid>`, which uses
NSRunningApplication, CGWindowList and AXUIElement. Raw output is in
`probe-hill-corner.json` and `probe-lantern-lane.json`. Both processes were then
stopped with `kill`. No other app was touched.

| | hill-corner | lantern-lane |
|---|---|---|
| bundle id seen by the OS | `...hill-corner.gc3e4f89` | `...lantern-lane.gc3e4f89` |
| active (frontmost) app | true | true |
| activation policy | regular | regular |
| main window title | `Omni ASCII Engine — hill-corner` | `Omni ASCII Engine — lantern-lane` |
| main window bounds (pt) | 1320x1050 at (560,30), on screen, layer 0 | 1320x1050 at (560,30), on screen, layer 0 |

Each process also owns a small untitled 84x77 window on layer 3. The viewer code
creates only one window, so this is probably an AppKit helper window. It was not
investigated.

## What could not be checked from this shell

- System Events: `osascript -e 'tell application "System Events" to get name of
  first process whose unix id is <pid>'` timed out after 20 s (`system-events-attempt.txt`).
  That query does not touch the viewer at all. So this worker's shell lacks (or is
  waiting on) the Automation permission for System Events. The hang is not
  evidence about the viewer.
- Accessibility: `AXIsProcessTrusted()` is false for this shell, and
  `AXUIElementCopyAttributeValue(app, AXWindows)` returned `-25211`
  (kAXErrorAPIDisabled) in 244–364 ms. That error comes from this shell having no
  permission. The app answered quickly and did not time out, but the window list
  could not be read this way.
- Therefore: whether the supervisor's automation now attaches is UNVERIFIED. The
  pacing fix addresses the one cause found in the code, but I could not prove it is
  the only cause.
- Real keyboard, mouse wheel, drag-resize, controlled movement and Esc on the new
  scenes: UNVERIFIED until the supervisor tests.

## Follow-up: supervisor real-UI check (Codex via CUA, about 09:15 UTC 2026-12-04)
Recorded on main by the integrator (chat-17) from the supervisor's message; the
display worker is closed. Observations are the supervisor's, not the integrator's.

- Bundle: `/Users/puhonghan/Desktop/omni-ascii-engine/.worktrees/vq-display2/.local/target/macos/Omni hill-corner c3e4f89.app`
  (built from `wt/vq-display2` at c3e4f89, before content6). Attach succeeded this
  time, with no timeout; screenshots were viewed.

| Input | Result |
|---|---|
| Right arrow | the composition pans sideways (observed) |
| Wheel down 2 pages, then `-` twice | the scene shrinks to a tiny centre view (observed). Wheel and `-` were not isolated, so each alone is still UNVERIFIED; zoom feel not judged |
| `R` | default composition restored (observed) |
| Escape | the process exits; AX then returned procNotFound (observed) |
| Wheel alone, `-` alone, drag resize, IJKL controlled movement | UNVERIFIED |
| Any check on the newly integrated build | UNVERIFIED |

The picture is the old pre-content6 look (X coat, big roofs). It is not evidence
for the R12 visual fixes. This is candidate-bundle evidence only, not a PASS for
the integrated build.
