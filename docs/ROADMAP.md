# Omni ASCII Engine — continuous delivery roadmap

Updated 2026-12-04 midday supervisor check. Total acceptance: `.kiro/specs/engine-delivery/requirements.md` F1–F8 plus supplemental Case B. Reusable engine, not a full game.

## Midday baseline and evidence

Initial main 45a4d71, clean. Remote demo-vq-7 → 77dbb2c95a48aaf45e75bb532297196b8d7e67ec; delivery/demo-vq-7 → 726acaf verified directly. Keep earlier tags. Midday report: `reports/engine-delivery/supervisor-2026-12-04-midday.md`. Python 3.9 example/frozen-library issue and window identity fixes have landed. Freeze logs at dd542d8 report 271 Rust tests, 40 Python tests, 14470 C++ checks and identical frames across ten parity runs; no new supervisor rerun claimed.

Actual integrated hill-corner 77dbb2c OS tests now show pan/reset, keyboard zoom and wheel zoom independently, one controlled-movement direction, resize and exit. Other layouts/successors and full movement/collision paths still need scoped evidence. F2 FAIL; F7 cannot pass solely from these inputs. Content9 stills improve brightness/separation but retain slab-like coats; static vehicle showcase is readable but has no proven follow motion yet.

## Active queue

| Order | Next concrete acceptance | Owner / dependency |
|---|---|---|
| N1 complete | Python 3.9/3.12 example and frozen-library fixes, display2 integrated | Existing evidence retained; do not reimplement |
| N2 scoped UI evidence obtained | Preserve 77dbb2c actual OS results; recheck successor app and remaining input paths | Supervisor + integrator app identity |
| N3 light continuity and Case A quality | Fix >8-light selection discontinuity and view shipped 12-light scenes; refine figures/materials if still flat after integration | wt/vq-core7 now running; content9 45a4d71 landed; independent visual review |
| N4 freeze complete; dynamic case running | Use ADR 0007 and revision-1 APIs; deterministic leader turns/stops/restarts, companion follows, mounted lamp illumination/occlusion; >=10s full/close motion evidence | wt/vq-content10 sample/controller; integrator owns ABI/schema and same-script C++/Python replay |
| N5 integration | Frozen-artifact complete cell/state parity for dynamic B plus Case A regressions; F1–F8/B1–B6 evidence; stable successor demo and actual input review | Integrator, reviewer, supervisor; stage completion immediately triggers remaining fixes |

Do not repeat completed API freeze or duplicate workers. B supplements A. Numerical roof/luma improvements are diagnostic evidence, not visual acceptance; static headlights and vehicle poses do not pass B2/B3/B5/B6. No benchmark/profiling/FPS/RSS/cost work.

## Stable release and deadline

Deadline: 2026-12-04 22:00 Europe/London. Keep demo-vq-6 and earlier tags intact. Each verified successor gets a new immutable tag and exact run/media instructions; incomplete dimensions remain visible. No automatic competition submission or publication.

## Coordination

Kiro conductor chat-16-1796323599; integrator chat-17-1796323802. Last observed integrator plus newly dispatched core7/content10; earlier work completed. Recheck before assigning work.

Latest user instruction restores continuous supervision after earlier morning stop arrangement. Project conductor/children Trust authorized and set. Automation omni-ascii restored ACTIVE every four hours for supervisor thread; do not duplicate. Fallback scheduling must not delay ready packages. Independent Codex goal tool still reports paused; restoration unverified. Continue authorized work without misreporting state. Only explicit user pause/cancel or actual total acceptance ends supervision. No benchmark, profiling, FPS/RSS or cost measurement.
