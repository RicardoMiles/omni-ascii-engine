# V6 supervisor review — partial, not final PASS

2026-12-03 21:25–21:28 UTC. Worker source commits bdbccd2 (implementation) and af85d28 (evidence), wt/vq-display. No perf/cost work.

Actually opened in image viewer: courtyard-1280x800-start.png and courtyard-900x1000-panzoom.png under display worktree docs/reports/visual-quality-prototype/evidence/v6/. The first shows the complete courtyard, including bottom/right edges, centred with large margins. The second demonstrates scripted pan/zoom with larger glyphs. These establish rendered image fit at tested dimensions, not live input handling or reference-quality art. Large unused canvas and tiny letter-marker characters remain visual-quality work.

Read implementation: fit_grid selects integer glyph-cell size against grid and surface dimensions; coordinates stay independent of world/camera. Small-window fallback still clips below minimum supported size; OS min-window and high grid/DPI combinations need actual verification. Single current scale factor 2 does not prove cross-display DPI transitions.

## Real OS input attempt: UNVERIFIED
Created a local test-only .app launcher under .local/V6 Review.app referencing the worker's release binary and courtyard with --window-size 1280x800 (no input script). Process did run (first pid 60218, second pid 60803), but CUA getApp could not attach an accessibility surface: initial calls timed out; bundle-id selection timed out; process-name selection returned invalid app. Inventory did show the bundle as running. After verifying process identity each owned test process was terminated; no external user app was killed.

No keyboard/mouse or live resize was sent to an attached render window. Do NOT mark input PASS or “verified by supervisor” without qualification. The failure is desktop-tool attachment, not proof of an engine crash. Next: provide a properly identified native app bundle/default scene launch entry and retry CUA, or another supported attachment path. CLI screenshots still useful but cannot substitute.

## Motion evidence gap
Worker sample simulates 600 ticks but --every 60 writes only ten widely spaced frames. This can check broad states, not gait smoothness, shimmer or continuity. For V5/V8/F2 final acceptance, capture an actual continuous sequence at enough temporal density to observe each pose transition, or real video; store a compact played clip and original sequence metadata. This is simulation evidence generation, not a frame-rate measurement/benchmark. Do not claim 10 seconds continuous motion from sparse contact samples.
