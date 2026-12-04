# Supervisor midday check — 2026-12-04

Check started 12:47 UTC, Europe/London. This report separates directly observed results from Kiro test logs. No performance or cost measurement.

## Repository and execution

Initial main 45a4d71, clean. Verified origin directly with git ls-remote: demo-vq-7 peels to 77dbb2c95a48aaf45e75bb532297196b8d7e67ec; delivery/demo-vq-7 at 726acaf0afad270bd3133c57e8d38bd9fe31875f. Existing tags unchanged. Case B freeze and wrappers are implemented, not merely planned: 910e8a3, 585215e, bb3aa33, 03cc2b3, dd542d8; design/ADR 30557b3; evidence 732e9ed. Content9 landed at 45a4d71.

Read freeze evidence: reported 271 Rust tests passed, one ignored; 40 Python tests; 14470 C++ checks; ten frozen-library parity runs. These logs were inspected, not independently rerun in this check. They cover API and static scenes, not completed B1–B6 motion acceptance.

Kiro conductor initially had one running integrator item (freeze/checks), 37/38 done. Following supervisor dispatch it reused idle workers on wt/vq-core7 (light-selection discontinuity, moving-lamp and 12-light Case A checks) and wt/vq-content10 (driven cars, deterministic Rust follow controller/pose script, mounted lights and dense video). Integrator owns common interfaces, three-language replay and serial integration. No duplicate task tree. Subsequent filesystem check confirmed wt/vq-core7 has an actual edit to crates/omni-core/src/light.rs; content10 had no visible edits yet at that particular check, so its code progress was not claimed.

## Actual native UI check — integrated demo-vq-7

App: `/Users/puhonghan/Desktop/omni-ascii-engine/target/macos/Omni hill-corner 77dbb2c.app`.
Bundle id: dev.omni-ascii-engine.hill-corner.g77dbb2c. Executable sha256 independently checked: e9edfbe1cf0d2817db238200ce44d90f65635d7e4533d4d2f6615276f731bb17, matching acceptance.md R12. Identity selected by the full supplied path. Source 77dbb2c, before content9 and Case B schema v3. Used CUA OS keys, wheel and drag; no input-script substitute. Screenshots inspected live in the supervisor tool transcript; no separate screenshot files exported.

| Check | Direct observation |
|---|---|
| Open/attach | Named hill-corner window opened, real character scene visible; no timeout |
| Keyboard minus alone | One minus key produced a visibly smaller scene with more surrounding ground |
| Wheel alone | After the minus result, wheel up 0.1 page visibly enlarged scene to a close view; no keyboard zoom in this step. Coarse response, not a calibrated mouse-sensitivity judgement |
| Reset/pan | R restored default scale; two Left presses shifted composition horizontally |
| Controlled movement | Held L for 3 seconds: blue lamplighter changed position/limb pose; buildings stayed fixed. Only this movement direction tested, not all IJKL/U/O or collision paths |
| Resize | Dragged bottom-right from (2634,2094) to (2050,1550); screenshot changed from 2640x2100 to 2056x1556, character viewport remained fitted and scene readable |
| Exit | Escape; subsequent app inventory no longer contained bundle id |

This closes the previous blanket lack of integrated-input evidence for these operations on hill-corner 77dbb2c. It does not certify every layout or successor build, continuous no-flicker behavior, motion responsiveness quality or total F7. F2 remains FAIL. Early screenshots included capture/OS overlays outside the render viewport; no cause attributed to renderer.

## Visual check

Directly inspected integrated demo-vq-7 at full and zoomed scale. Figures and clothing remain blocky/flat, roofs and broad repeated glyph surfaces dominate, scene is dark. Confirms F2 FAIL; input success is not visual acceptance.

Separately opened content9 stills (r13-content/after): full-hill-corner.png, case-b/rover-oblique-f1.png, full-case-b-static.png. Hill-corner walls and figures read brighter; warmer light and smaller roof proportions improve separation. Coats still look like broad repeated bracket-pattern slabs with limited face/limb articulation. The original rover is recognizable as a vehicle (hood, windows, roof rack, tyres, lamps), with front/oblique/side samples in the full sheet. Still image is an asset showcase, not a following scene. Vehicle surface shading and curvature remain simpler than the Case B reference previously observed. Neither animation, attached light motion nor full B1–B6 has been seen on content9. Brightness and roof metrics alone cannot pass F2.

## Next acceptance packages

1. Core7: fix >8-light cut discontinuity; new Case A scenes now use 12 lights, so this is a current regression risk. View motion on the shipped scenes as well as the synthetic test; no performance sampling.
2. Content10: B2/B3/B4 driving, turns, stop/restart, following limits, world illumination and blocker crossing; save exact pose script and >=10s actual video with full/close views.
3. Integrator: replay the same script through Rust/C++/Python on a frozen library and compare every cell/state checkpoint, including bad input/resource release; preserve old scenes. Real examples, not API-presence-only tests.
4. Review F2 separately for Case A and B. Figure shape/material refinement must continue if current integrated lighting does not solve it. Do not substitute an always-bright figure or fixed route fill for demonstrated moving-light behavior.
5. Produce successor exact app/hash and immutable demo tag before 22:00 London. Keep demo-vq-7 and demo-vq-6 intact; no auto-submission/publication.

Supervisor goal tool remains paused; no supported resume tool available. This does not change authorized Kiro work or active four-hour fallback. Do not report goal restoration as verified.
