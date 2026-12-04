# Omni ASCII Engine — continuous delivery roadmap

Updated 2026-12-04 after morning review. Total acceptance: `.kiro/specs/engine-delivery/requirements.md` F1–F8 plus supplemental Case B. Reusable engine, not a full game.

## Observed baseline

Main last inspected at 42f1eba. Stable demo-vq-6 → c00234cfb772bc277248053c54ea89dfe6324f5c; tag and delivery/demo-vq-6 branch verified on origin. Remote default main was still 52da712 at that check. See `reports/engine-delivery/demo-index.md` and `reports/engine-delivery/morning-2026-12-04/README.md`.

Morning review: 249 workspace tests passed, one benchmark ignored; fmt/clippy/release and C++ checks passed. Python 3.12 serial three-language parity passed for 21 files; advertised Python 3.9 real example failed at Path.write_text(newline=...). Actual viewed stills and movie leave F2 NOT PASSED: blocky figures, repetitive surface glyphs, roof-heavy composition and weak figure/light separation. New-layout native input remains UNVERIFIED because window attachment failed. These are work items, not permission to reduce acceptance.

## Active queue

| Order | Work and acceptance | Ownership / dependency |
|---|---|---|
| N1 Compatibility | Fix real Python 3.9 example; freeze/copy tested library before binding runs; review/integrate display2 1383cf7 | Existing integrator; bindings edits in progress. No concurrent library rebuild during examples. |
| N2 Native experience | Exact integrated app path/hash and unique bundle identity; actually view and test pan/zoom/reset, movement, resize, exit | Integrator prepares; supervisor uses actual OS input. Scripted checks separate. |
| N3 Case A visual repair | Integrate core6/content6; inspect figures, patterns, warm light and composition at full/close scale and in motion | Existing core6/content6 and R12 review; failed dimensions immediately become repair packages. |
| N4 Case B reuse | Freeze generic pose/yaw/light attachment and sample-controller limits; original vehicle/following companion, moving illumination/occlusion and same-core language examples | Next natural integration boundary; case-b-vehicle-follow.md B1–B6; isolated worktrees and explicit owners. |
| N5 Delivery | Both references compared to actual output; language examples/parity, real input, correctness, acceptance and immutable demo index | Integrator, independent reviewer and supervisor; F1–F8 remain stop condition. |

Case B supplements Case A; known figure/material/light defects must not be abandoned. Overlap independent slices after freezing contracts/ownership. A completed task board is not total product acceptance.

## Stable release and deadline

Deadline: 2026-12-04 22:00 Europe/London. Keep demo-vq-6 and earlier tags intact. Each verified successor gets a new immutable tag and exact run/media instructions; incomplete dimensions remain visible. No automatic competition submission or publication.

## Coordination

Kiro conductor chat-16-1796323599; integrator chat-17-1796323802. Last observed R12 review, compatibility, core6/content6 running; display2 complete. Recheck before assigning work.

Latest user instruction restores continuous supervision after earlier morning stop arrangement. Project conductor/children Trust authorized and set. Automation omni-ascii restored ACTIVE every four hours for supervisor thread; do not duplicate. Fallback scheduling must not delay ready packages. Independent Codex goal tool still reports paused; restoration unverified. Continue authorized work without misreporting state. Only explicit user pause/cancel or actual total acceptance ends supervision. No benchmark, profiling, FPS/RSS or cost measurement.
