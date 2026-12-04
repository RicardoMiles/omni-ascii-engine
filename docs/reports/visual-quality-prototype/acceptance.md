# Acceptance — visual quality prototype (V1–V9)

Milestone under engine-delivery F1–F8 (`../engine-delivery/acceptance.md`).
Build: `65a8108` (tag `demo-vq-2`), 2026-12-03, macOS 26.6 arm64 (Apple M2 Pro),
rustc 1.95.0. Performance: NOT MEASURED (user decision). Written by the
integrator (chat-17) 2026-12-03 after 22:36 UTC (see commit time); an independent review follows.

| ID | Status | Evidence | Notes / limits |
|---|---|---|---|
| V1 3D state → CharacterFrame; visual vs collision separate | PASS | ADR 0005; `crates/omni-core/tests/api_shape_v2.rs`, `visual_geometry.rs` (overhang outside collision box renders; render == raycast per cell); round-1 goldens unchanged; `cargo test --workspace` 236 passed | No colour framebuffer: render writes cells from per-cell rays (`render.rs`, `surface.rs`) |
| V2 reusable non-box assets | PASS | `assets/models/*.json`; `../engine-delivery/r3-evidence/out/full-*.png`, `close-house.png`; `visual_geometry.rs` | Steep wedge roofs, carved arches, rails, trees, conifers, lamp posts |
| V3 position-anchored character materials | PASS | `close-house.png`; `crates/omni-core/tests/visual_lighting.rs` (one-cell pan shift exact, object/world anchors, seeds) | Visual judgement of material richness vs reference is F2 (UNVERIFIED) |
| V4 local warm light, falloff, N·L, occlusion | PASS | `lamp-on/off/blocked.png` (same camera/frame); `visual_lighting.rs` (lamp on/off, blocker, self-shadow overhang), `visual_tone.rs` | Viewed: warm pool present / gone / cut |
| V5 original environment + recognisable walking character, ≥10 s | PASS (engineering) / UNVERIFIED (reference gap) | `close-character-f1.png`, `dense-character-close-sheet.png`, `dense-lantern-lane.mp4` (720 frames); `../engine-delivery/visual-gap.md` | Gait seen on the contact sheet; mp4 not played by integrator |
| V6 aspect/DPI/window fit, pan/zoom/reset | UNVERIFIED | `evidence/v6/` (two window sizes, letterbox, no crop; display worker); supervisor-observed on the .app (courtyard): arrow pan, `=` zoom ×2, `R` reset PASS as observed | Wheel, resize, Esc: UNVERIFIED; real input on the new layouts not observed |
| V7 second layout, same API/format; old scenes load | PASS | `assets/scenes/hill-corner.json`; `crates/omni-scene/tests/scene_samples.rs`, `scene_v2.rs`; v1 goldens and courtyard frame byte-identical | No scene-name branches (data only) |
| V8 determinism, no swim/flicker | PASS (tests) / UNVERIFIED (viewed motion) | determinism tests in `visual_*`, `ffi_parity.rs`; three-language parity identical; sheets viewed, no glyph re-roll seen between tiles | Continuous playback review pending |
| V9 run entry, raw evidence, log, commits | PASS | `../engine-delivery/demo-index.md`, `execution-log.md`, `../engine-delivery/r3-evidence/README.md`; real-time commits | Not pushed (see engine-delivery F8) |
