# Case B — vehicle and following companion

Status (2026-12-04, after the R14 review of demo-vq-8 ee41f6f): IMPLEMENTED, NOT ACCEPTED. B5 PASS (Rust/C++/Python replay identical, reproduced by the review). B2 and B3 met on numbers and viewed stills. B1 partial (side/oblique read as a car; rear and companion weak). B4 spacing/bounds met, motion clarity FAIL (car parts flicker in turns, R14-1). B6 UNVERIFIED (no per-dimension reference comparison; real input not tested). Evidence: `docs/reports/engine-delivery/case-b/drive.md`, `r14-evidence/README.md`, review `.local/review/r14-acceptance-review.md`. Added 2026-12-04 from the user's second demo-case reference. This is a test of a reusable engine, not a new full-game project.

## Reference and observation boundary

- Case A remains https://www.instagram.com/reel/Df_JH2FhK_G/ (architecture / walking character).
- Case B is https://www.instagram.com/reel/DggPO0pxGbW/ (ascii_and_pixels). The caption says “You now have a friend following you!”.
- Codex independently opened Case B in the in-app browser on 2026-12-04, dismissed the sign-up overlay and inspected wide and close playback images. Observed: dark green environment, a readable vehicle front/body/window outline assembled from varied characters, yellow headlamps and a lit area on the ground, scattered yellow-green bright points. Close-up uses visibly different horizontal, vertical, diagonal and dense glyph groups to distinguish surfaces.
- This was sampled browser viewing, not exhaustive frame analysis. The source chat separately observed vehicle position/heading changes. Precise following lag, collision/pathfinding, lighting implementation and performance are NOT verified from the reference. Do not assert a particular engine, shader, physics or AI algorithm.
- The requirements below are our reproducible test design. They are not reverse-engineered claims about the author's implementation. Use original assets, not copied video art.

## Purpose and scope

Prove that the same Rust native-character core can express moving vehicles and attached lighting as well as buildings and walking figures. Reuse the same scene loading, materials, transforms, light/visibility evaluation, CharacterFrame and C ABI. Keep the fixed oblique camera with pan/zoom/reset; vehicle yaw is world state, not a request for free-camera UI.

Minimal sample: a leader vehicle and a distinguishable following companion, a dark ground plane/environment, a few original props with a deliberate foreground/background occlusion crossing, and headlamps attached to the moving vehicle. A deterministic script moves, turns and stops the leader; a small example-level follow controller drives the companion through public APIs. No racing game, traffic system, quest system, complex navigation, wheel physics or new editor is required. Decorative firefly-like points are secondary to vehicle readability and real ground illumination.

## Acceptance (B1–B6)

| ID | Required result | Evidence / relation to total contract |
|---|---|---|
| B1 Asset and pipeline reuse | Original vehicle asset exposes a readable hood/body, roof/window and front/side outline at multiple yaw angles; the companion reuses the format with a distinguishable variant. True 3D state directly creates cells. | Full scene plus front/oblique/side close-ups from one asset; shared renderer/schema; no scene-name branch, sprite billboard or pixel-frame conversion. F1/F2/F3, V1/V2/V7. |
| B2 Repeatable movement and following | Fixed seed/steps/input script includes forward movement, at least two heading changes, a stop and restart. The companion follows with a documented target spacing and bounded turn response; it settles at the stop without persistent overlap or oscillation. | Saved script, state checkpoints and actual viewed motion; repeat run yields the same state/frames. Integrator chooses simple numeric limits and records them before implementation. This is a sample controller, not a general pathfinding promise. F3/F7, V8. |
| B3 Attached lights illuminate the world | Lamp position and orientation move with the car. The visible ground-light region changes coherently with translation/turning; a solid blocker occludes it. Lamp-off changes surrounding surfaces, not just lamp glyphs. | Matched pose/camera on/off/blocked frames, before/after-turn frames and tests of light attachment transforms. A directional headlamp model may be added through the general light API if required; do not paint a screen-space glow or fake the lit patch in the scene. F2/F3, V4. |
| B4 Occlusion, material and motion clarity | Vehicle/prop depth ordering remains correct as vehicles pass in front and behind. Surface patterns remain tied to the model; no random texture swimming or disappearing body parts through turns. | Near/far crossing checkpoints, close motion views, deterministic regression. Vehicle pose changes must not silently leave old collision/visual bounds behind. F1/F2/F7, V3/V8. |
| B5 One core across Rust/C++/Python | All three callers load the same Case B scene and drive the same poses/input/light sequence, then read complete CharacterFrame and handle errors/release. | Real example runs and per-cell size/glyph/fg/bg/object/depth comparisons on frozen code/library. If pose/light-attachment operations are missing, extend the shared facade deliberately; wrappers must not implement their own rendering. F4/F5/F6. |
| B6 Reviewable delivery | Runnable scene entry, full and close views, and at least 10 seconds of actual continuous motion including turns, stop/restart, follow and moving illumination. | Commit/seed/step/camera/grid/window/script and exact commands; separate actual OS input from scripted playback; per-dimension Case B reference comparison. Preserve Case A regression evidence and stable tags. F7/F8, V6/V9. |

Every B item starts NOT IMPLEMENTED / UNVERIFIED until evidence exists. Case B does not pass F2 by itself; Case A's outstanding character, material, lighting and composition gaps still require repair. Do not label a pair of moving boxes or an unlit car model a successful reproduction.

## Next work package at a natural integration boundary

1. **Integrator / current conductor:** finish necessary in-flight compatibility and native-window fixes first; inspect current worktree owners. Freeze a small generic pose/light-attachment/controller boundary, scene data version behavior and numeric follow limits. Audit actual APIs instead of assuming translate-only input also supports yaw. Keep backward compatibility where possible; breaking ABI changes require versioning and matching wrappers. Record ownership in the current design before dispatch.
2. **Core/API slice if needed:** reusable entity pose and local-to-world light updates, appropriate visual/collision bounds and visibility; preserve Case A and v1 regressions. Shared manifests/schema/ABI belong to the integrator; no second renderer.
3. **Assets/sample slice:** original vehicle library, companion variant, Case B scene, example-level deterministic follow controller and script. Reuse public APIs; swapping scene or asset data must not require renderer edits.
4. **Binding/verification slice:** drive identical Case B operations from Rust/C++/Python using the frozen library, produce B1–B6 evidence, and run the existing engineering checks. Do not concurrently rebuild the library while examples are using it.
5. **Review/materials:** compare to both references, list remaining gaps, and add the vehicle case as the second-scene segment in the demo recording plan. Use a new immutable stable tag only after verification; leave demo-vq-6 unchanged.

The conductor may reuse available workers or allocate isolated worktrees after checking current ownership. This spec is not a command to interrupt active edits or duplicate the ongoing R12 review.

## Evidence location and limits

Use `docs/reports/engine-delivery/case-b/` for the eventual acceptance table, exact reproduction commands and full/close/motion media. Keep author observation, engine measurement and design decisions distinct. Mark unavailable visual/input checks UNVERIFIED rather than PASS.

No benchmark, profiling, FPS/RSS sampling, cost comparison or new hardware claim. Necessary correctness, crash/interaction fixes and resource ownership tests remain allowed. Competition deadline stays 2026-12-04 22:00 Europe/London; preserve a runnable fallback early. No automatic competition submission or repository publication. The user's later 2026-12-04 instruction resumes continuous supervision; Case B is part of that existing goal, not a separate restart or duplicate task tree.
