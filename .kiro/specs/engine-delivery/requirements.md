# Engine delivery — stable acceptance contract

## Tonight's milestone override — 2026-12-04 evening

User explicitly defers character fine detail to the next stage and permits that compromise in this release. User selected the newer content12 after viewing same-frame screenshots. Follow `.kiro/steering/release-validation.md` for the exact frozen-build checks and accepted appearance tradeoff. The F1–F8 table below remains the long-term contract; report tonight's release acceptance separately. Do not require reference-level character polish before shipping tonight, or relabel the incomplete long-term F2 as PASS.

User authorization: 2026-12-03. Status: ACTIVE, not achieved.
Reference Case A: https://www.instagram.com/reel/Df_JH2FhK_G/
Supplemental reference Case B (user added 2026-12-04): https://www.instagram.com/reel/DggPO0pxGbW/ . The vehicle/following reuse case and its required evidence are defined in `case-b-vehicle-follow.md`; it extends F2/F3/F6/F7, does not replace Case A or lower its visual bar.

| ID | Final required outcome | Evidence |
|---|---|---|
| F1 | Rust reusable native-character engine: real 3D state directly produces CharacterFrame, collision/visual proxies independent; no conventional 3D color framebuffer to ASCII | Architecture/code review, correctness regressions, Rust example using public API |
| F2 | Visual quality comparable to reference across silhouette/detail, readable character animation, surface-varying glyph materials, cold/warm lighting and occlusion, composition, continuous-motion stability | Actually viewed reference and current full/close/continuous output; per-dimension comparison with material gaps fixed. If reference cannot be viewed, explicit UNVERIFIED; no invented details or final PASS |
| F3 | Data-driven reusable original assets and at least two layouts use same API/schema, fixed oblique pan/zoom/reset; no scene-specific engine branches | Both layouts rendered, old scene loading/migration tests, actual window/input checks; visual milestone V1–V9 linked |
| F4 | C++ usable binding invokes the same Rust core and scene; caller can load, step, control camera/light, obtain CharacterFrame, handle failures and release resources | Real build and run of C++ example, header/library/wrapper documentation, ABI version, invalid-input and ownership/destruction evidence |
| F5 | Python usable package invokes the same Rust core and scene, with the equivalent meaningful flow | Real install/import AND executed scene example; deterministic output comparison, Python errors and explicit close/context-manager evidence |
| F6 | Rust/C++/Python examples demonstrate consistent state/frame for same scene, seed, input and steps; interfaces do not reimplement renderer | Reproducible commands, saved outputs/comparison, build/runtime platform and limits, failure propagation tests; no empty wrappers |
| F7 | Integrated stable version is runnable and reviewable; correctness, release build, visual and real input verified independently | fmt/clippy/workspace tests/release green; full view/asset and character close-ups/at least 10s continuous evidence from actual build; actual keyboard/mouse distinguished from scripts |
| F8 | Delivery recorded, reusable setup/run/docs and source history, stable demo/materials available before competition deadline where possible | Stable commit/tag and reproducible checkout/run path, acceptance.md F1–F8 with links, visual-gap.md, execution log, recording/materials index, actual remote status |

## Finish and evidence rules
All required outcomes need actual evidence. Stage completion, dispatch, compilation, task-board Done, three visual probes and V1–V9 are not final completion. Material visual gaps require the next repair work package. Do not reduce standards to end the run; exact copying or pixel equality with the reference is not required. Missing reference access prevents claiming F2 PASS but does not stop independent engineering work.

Do not benchmark/profile/sample frame rates or RSS or run cost studies. Performance = NOT MEASURED by user request, not a failed gate. Preserve correctness tests and repair crashes/cropping/unresponsive behavior as needed for usability. Only claim platforms actually run.

Competition deadline: 2026-12-04 22:00 Europe/London. Save the first useful stable demo early; subsequent development remains isolated/reversible. Deadline is not permission to claim incomplete requirements passed. No auto-submission or public-repository conversion. Complete game, editor, free-rotation UI and arbitrary mesh import remain later work.
