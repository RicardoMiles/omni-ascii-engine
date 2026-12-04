---
inclusion: always
---
# Product overview — Omni ASCII Engine

## Latest milestone scope — 2026-12-04 evening

用户明确：人物精细度作为下一阶段，本次稳定版先妥协。今晚优先交付可运行、比 demo-vq-8 整体改善且验证过的版本。用户看过同帧对比后已选择新版人物 content12，接受本次衣服重复字符块的取舍；长期参考级画质目标保留。冻结版本的测试要求见同目录 `release-validation.md`；不要继续将人物精细度当作本夜发布阻塞，也不要把延期记成 F2 已通过。

## Purpose
构建通用、轻量、原生 ASCII 的游戏开发引擎和渲染管线。世界具有真实三维空间逻辑，最终画面直接由二维字符网格表达；通过投影、遮挡、尺度与明暗形成空间感。字符是渲染的基本计算和输出单元，不能先用传统 3D 引擎生成像素图像再套 ASCII 后处理。

该项目服务不同游戏和场景。参考视频是视觉质量标杆；达到有吸引力、细节丰富、运动中稳定的字符画面，与低硬件／低运行成本同为核心产品目标。参考不是要复制的游戏或完整产品定义。核心交付是可复用库、数据驱动场景与资产格式、运行管线与开发示例。

不能用“原生字符管线已运行”“空间关系正确”或“自动测试全绿”代替视觉目标。也不能仅在简单方块场景证明速度，就声称具备参考画质下的性能优势。长期效率结论需要在实际画质场景上验证；用户最新要求本轮不做成本／性能测量，先实现视觉，不以测量阻塞交付。

## Target users
1. 使用 AI 编程的独立开发者和小团队，希望快速构建可商用、运行开销低的游戏；优先提供清晰的 Rust API、可自动验证的行为、编译器反馈和可复现示例。
2. 传统游戏／图形开发者，包括具有 Unreal、Godot 等经验的工程师，需要可理解、可集成的高性能引擎；C++ 接入是第二优先级，Python 是第三优先级。Unity/C# 迁移不是首阶段的重点。
普通玩家是间接受益者：目标是在普通／低配置机器上获得可玩的体验。

## Product and business objectives
- 降低独立游戏的开发、运行和硬件成本，扩大创作者与玩家的可及性。
- 形成独特且可配置的字符美学，让开发者用同一个引擎表达不同游戏内容。
- 支持商业游戏制作：重视依赖、字体和素材授权可追溯，避免运行时绑定付费云服务。
- 让 AI 和人类都能扩展引擎：模块边界明确，示例可运行，失败可诊断。
- 用基准数据证明效率，不承诺未经测量的“比 Unity／Unreal 更快”。用户于 2026-12-04 选择 Apache-2.0：引擎代码及原创示例、场景、模型允许依条款商用和闭源集成；第三方组件保留各自许可证。收费模式、收入目标和商业 SLA 尚未确定。

## Long-term capabilities
- 三维坐标、空间占用、遮挡及一致的世界逻辑。
- 相机最终支持自由旋转；数据和渲染接口不可把某个斜视角硬编码成世界模型。
- 可配置字符表、颜色、字符材质、灯光／明暗表达、动画和交互。
- Rust 优先；C++ 通过稳定边界接入同一核心；Python 负责脚本／工具接入，重计算仍留在 Rust。
- 通用引擎逐步扩展；不把阶段原型等同于成熟商业引擎。

## First prototype — historical baseline (2026-12-03)
- Rust 可复用核心，固定正交斜视角，支持平移、缩放与重置。
- 原生字符网格、三维空间遮挡、不同高度的对象和简单运动／碰撞验证。
- 两个数据驱动的不同场景，共用同一核心，证明不是写死的单场景 demo。
- 桌面窗口展示、无窗口确定性输出、自动测试、性能报告、运行说明。
- 首次交付以当前 macOS 机器为实际验证平台；架构保留 Windows/Linux 适配，不声称已经验证。
- 第一轮未要求自由旋转 UI、完整编辑器、任意网格导入、完整物理系统、网络多人或完成 C++/Python 绑定。语言接入顺序仍为 Rust、C++、Python；具体阶段以当前 spec 为准。

## Current direction — visual quality and cost
- 第一轮验证了原生字符管线和三维空间逻辑；2026-12-03 视觉复核确认当前方块造型、固定面字符、角色标记和光照表达距离参考明显。第一轮通过的测试不能被解释为视觉达标。
- 下一轮应将轮廓、角色可读性、材质区分、照明层次、构图和运动稳定性转化为有画面证据的验收项。具体范围已在 `.kiro/specs/README.md` 指向的当前规格中定稿。
- 质量样板是引擎的验证载体：使用可复用资产／场景数据及公共 API，换布局或素材无需修改核心，不为某个 demo 写专用渲染分支。
- 保持真实三维世界与最终自由旋转方向；固定视角原型不能把所有视觉信息烘成唯一视角的平面图片。
- C++／Python 的语言优先级不变，但不能把它误读为当前应跳过视觉质量验证先做绑定。

## Reference
https://www.instagram.com/reel/Df_JH2FhK_G/
参考可见的造型细节、角色可读性、字符材质组织、冷暖与明暗层次、空间构图。使用原创或明确授权的资产，不复制作者素材、角色或游戏设定。不从视频观感推断作者的完整管线、硬件或帧率；本项目的效率优势必须另行测量。

2026-12-04 用户补充 **Case B**：https://www.instagram.com/reel/DggPO0pxGbW/ ，车辆／跟随伙伴场景，作为跨资产类型、动态灯光和运动复用的测试案例。它补充原 **Case A**（建筑／行走角色），不替换其美术质量门槛。两案例共用原生字符核心、资产／材质／灯光 API 和语言绑定，不成为两个专用渲染器或完整游戏。具体观察边界、验收与工作包见 `.kiro/specs/engine-delivery/case-b-vehicle-follow.md`。

## Current round decision (2026-12-03)
用户接受建议并要求执行：先完成非方块资产、表面变化字符材质、照亮周围的灯，再组装暗色／暖光原创样板，含可辨认行走角色。固定斜视角；自由旋转后置。C++/Python 原为后置项，现已由用户明确纳入本次持续交付，与视觉质量一并验收。本轮明确不跑性能／成本测量，不设帧率／RSS 门槛；低成本仍为长期目标，本轮不声称已证明。

## Continuous delivery objective — 2026-12-03
达到参考所体现的视觉质量，并交付 Rust 原生引擎与同核心 C++、Python 可用接口及各自运行示例。视觉按轮廓/资产细节、角色与动画、字符材质、光照与遮挡、构图、连续运动稳定性逐项实际对照；明显低于参考则继续修复。参考无法访问须保留未验证状态，不臆造细节。完整游戏属于后续长期项目。
语言优先级表示核心与边界的依赖关系，不要求所有画质工作结束后才开始绑定。接口冻结后可以并行，保持测试与真实视觉验收；仍不进行性能/成本测量。

## Active direction — 2026-12-04 after morning review
用户再次要求连续施工。早间实际对照已判定 Case A 的 F2 NOT PASSED：人物积木感、衣褶／曲面不足、材质大面积重复、屋顶过于主导、人物与背景光照分离弱。下一轮先修真实窗口启动／输入和 Python 3.9 示例兼容，再以可复用造型、表面材质和受光改善上述差距；Case B 车辆／跟随作为同核心跨内容验证纳入当前后续队列。保持已经可运行的 demo-vq-6，不用更多报告或摆件替代明显画质差距的修复。当前工作包以 engine-delivery/tasks.md 的最新续工队列为准。

## Active direction — midday 2026-12-04

Python compatibility, window identity and Case B pose/yaw/attached-light API freeze are implemented. Next delivery is dynamic reuse: deterministic leader/companion movement and moving illumination through the same Rust core and C++/Python replay. Preserve Case A quality work. Fix visible lighting discontinuities with more than eight lights before judging the new twelve-light scenes. Brighter images and readable static vehicle assets are progress, not reference-quality or motion acceptance. Current queue/evidence: engine-delivery/tasks.md and docs/reports/engine-delivery/supervisor-2026-12-04-midday.md.

## Active direction — afternoon 2026-12-04

Preserve demo-vq-8 while finishing desktop Case B pose playback, car framing/turn stability and Case A walking-character/face quality. R14 closes the >8-light energy defect and supplies three-language moving-scene parity, not F2 acceptance. content11 coat improvements have a reported motion-churn regression to fix before treating them as complete. Existing Kiro execution is quota-blocked as of 16:42 UTC; resume the same workers after account capacity is restored, without changing quality goals or silently changing models. Current queue and recovery evidence: engine-delivery/tasks.md and docs/reports/engine-delivery/supervisor-2026-12-04-afternoon.md. User's video workflow now runs entirely on Envision MacBook; no Hackintosh dependency.

## Account restored — 2026-12-04 18:41 UTC

User explicitly requested IAM login and approved Okta. Crew now explicitly runs as Company SSO / IAM Identity Center (not the separate Google CLI account). Live Crew account UI shows KIRO PRO, 4/1000 used, 996 remaining, overage used 0. This supersedes the earlier active-account quota block; the Google kiroween26 grant remains exhausted. No paid upgrade or overage setting changed. Resume the existing conductor/integrator/worktrees on claude-opus-5.5; verify actual new tool execution, not task-board status alone. Existing recovery snapshots and quality gates remain valid.

## Model gate after IAM switch — 2026-12-04 18:42 UTC

IAM login is complete and Crew showed 996 credits remaining. However, both its session picker and full Selectable Models list advertise only auto, claude-sonnet-4.5, claude-haiku-4.5, deepseek-3.2, minimax-m2.5, minimax-m2.1, glm-5 and qwen3-coder-next; claude-opus-5.5 is absent. Sending the resume message triggered an unexpected automatic switch from the previous Opus selection to auto. Supervisor stopped that turn after read-only work-ledger/git/resource checks were visible; no completed implementation is claimed. The mandatory Opus instruction has not been relaxed. Do not resume auto or another model without user choosing the change. Account restored is not equivalent to required model available.

## User model override — 2026-12-04

User explicitly requested the 1x model to reduce usage. Use **auto (1.0x credit multiplier)** for this project's conductor and all existing implementation/review workers. This supersedes the previous mandatory claude-opus-5.5 requirement and the IAM model gate; do not apply the change globally to unrelated projects. Auto is provider routing, not a guaranteed specific model or token reduction. Continue existing worktrees and preserve unfinished edits; no duplicate workers. Prioritize actual implementation and targeted validation, avoid repeated unchanged polling/full-suite reruns. Quality acceptance remains F1–F8/B1–B6; no performance/cost benchmarking. Do not purchase credits or enable overages.
