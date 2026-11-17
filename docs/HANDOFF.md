# Execution handoff — native character prototype

准备会话生成于 2026-12-03（UTC 05:10 左右）。本文件只交接，不含实现。执行会话以本文 + AGENTS.md + steering + spec 为准；冲突时以 AGENTS.md 与用户最新指令为准。

## 0. 必读（执行会话第一件事）
1. 确认 cwd = `/Users/puhonghan/Desktop/omni-ascii-engine`，不在 Crew 默认 workspace 实现。
2. 完整读取：`AGENTS.md`、`.kiro/steering/{product,tech,structure}.md`、`.kiro/specs/native-character-prototype/{requirements,tasks}.md`、`docs/KIRO-KICKOFF.md`、`docs/KIRO-RUNBOOK.md`、本文。
3. 用几行回报读到的核心约束，然后立即开工，不只给计划。

## 1. 准备时的实际状态
- 目录内只有准备包：AGENTS.md、README.md、.gitignore、.kiro/steering/*、.kiro/specs/native-character-prototype/{requirements,tasks}.md、docs/{KIRO-KICKOFF,KIRO-RUNBOOK,HANDOFF}.md。
- **尚无 Git 仓库**（`git status` 报 not a git repository）。尚无 Cargo workspace、design.md、代码。
- GitHub 远端、Rust 工具链版本、Git 身份均未在准备会话核对，执行会话自行核对。
- 准备时 macOS 报内存压力 WARN；派子 agent 前调用 `resource_status`，并发按实际余量（建议 ≤4 个写代码 worker）。

## 2. 不可违背的约束（摘要）
- **原生字符管线**：世界数据（显式 XYZ，右手系 Z 向上）→ 相机／可见性 → 每字符格深度竞争与材质求值 → `CharacterFrame`（glyph 0x20–0x7E、前景／背景色，调试含深度和对象 ID）→ 显示后端。禁止先产出传统 3D 像素颜色帧再转 ASCII。字形显示用的像素缓冲允许。
- **今晚相机**：固定正交斜视角 + 平移、缩放、重置；缩放只改可见范围，不改世界／碰撞坐标。接口不得把斜视角硬编码进世界模型（为后续自由旋转留路）。
- **遮挡按三维求解**，不靠绘制顺序或地面 Y 排序；稳定 tie-break 与明确浮点容差。
- **固定 simulation timestep**，渲染与模拟解耦；相同场景／种子／相机／步数 → 字符和颜色完全相同。
- **核心无 I/O**：omni-core 不知道文件系统、窗口、终端；依赖只向核心流动。
- **Rust 优先**；C++（C ABI + wrapper）第二、Python（PyO3）第三，今晚只写边界设计 ADR，不做空壳绑定。
- 库默认：winit、softbuffer、fontdue、glam、serde/serde_json、thiserror；锁版本、查许可证；字体须可再分发并附授权。
- 两个 JSON 场景共用同一核心：空间测试场 + 原创小型庭院／街景；禁止按场景名触发核心分支。
- 性能（release，160×90，~1,000 实体）：核心 p95 ≤16.7ms、完整窗口帧 p95 ≤33.3ms、RSS ≤256MiB；协议见 requirements.md Benchmark protocol。未达标写 FAIL，不缩小场景。
- 桌面效果必须实际运行并截图查看；无法检验写“未验证”。没跑过的检查不得写 PASS。

## 3. 会话与模型
- **所有执行会话、子 agent、审查 agent 一律固定 `claude-opus-5.5`。** `spawn_run` 时显式传 `model`（用执行环境实际列出的 claude-opus-5.5 id）。启动前确认可用；不可用则停止派发并向用户报告，**不得静默换模型或降级**。
- 主 agent（集成者）= 用户打开的干净执行会话。它独占：main 分支、Git index、日期提交、远端创建／推送、tasks.md / execution-log.md / acceptance.md 的最终写入。
- 子 agent 只在自己的 worktree／分支里改自己拥有的文件，用真实时间提交；不建远端、不推 main、不分配历史日期。
- 子任务说明里必须写明：项目绝对路径、worktree 路径、文件所有权、需读的 steering/spec、验收命令、停止条件、模型要求。

## 4. 并行方案

### 阶段 P0 — 主 agent 串行（无并行）
1. `git init -b main`；核对 `git config user.name/email`（不编造）；`gh auth status` + `gh api user` 确认账号（预期 RicardoMiles）；`gh repo view <owner>/omni-ascii-engine` 确认不存在后 `gh repo create omni-ascii-engine --private`，绑定 origin。认证失败则继续本地开发并记 BLOCKED。
2. 审阅后提交准备包（提交 #1，含本文）。推送 main 需用户在 Crew 审批卡确认。
3. 写 `.kiro/specs/native-character-prototype/design.md` + ADR（0001 字符原生管线、0002 世界表示与遮挡算法、0003 显示后端、0004 FFI 边界）。
4. 建 Cargo workspace、`rust-toolchain.toml`、四个 crate 骨架，并**冻结公共接口**（下节）。`cargo fmt/clippy/test/build --release` 全绿后提交。

### 冻结接口（P0 必须产出，子 agent 只消费不改）
- `omni_core`：`Vec3`/AABB 类型、`ObjectId`、`World`（实体 + 占用）、`Material`/`Palette`、`Camera`（basis、平移、缩放、重置、字符宽高比）、`CharacterFrame`/`Cell`（glyph、fg、bg、depth、object_id）、`render(&World, &Camera, &mut CharacterFrame)`、`Simulation::step(dt_fixed)`、`CoreError`。
- `omni_scene`：场景 JSON schema v1 字段表与 `load(&str) -> Result<SceneDesc, SceneError>`、`SceneDesc -> World` 的签名。
- 接口变更只能由主 agent 修改并通知所有 worker。

### 阶段 P1 — 并行（各自 worktree，路径 `.worktrees/<name>`，已在 .gitignore）
| Worker | 分支 | 独占文件 | 内容 | 验收 |
|---|---|---|---|---|
| W1 core-render | `wt/core-render` | `crates/omni-core/src/{camera,render,frame,material}.rs` + 其 tests | 投影、字符级深度竞争、材质／明暗、文本/JSON 导出 | 前后互换、同 XY 不同 Z、桥上／桥下、相交／边界夹具；确定性 |
| W2 core-sim | `wt/core-sim` | `crates/omni-core/src/{world,simulation,collision}.rs` + tests | 占用、ID、验证、固定步长运动、3D AABB 碰撞 | 不同高度不被 2D 错挡；分离测试；上限／非法值 |
| W3 scene | `wt/scene` | `crates/omni-scene/**`、`assets/scenes/**` | schema、校验、加载、两个场景 JSON | 非法输入不 panic、不超量分配；两场景可加载 |
| W4 desktop+cli | `wt/frontends` | `crates/omni-desktop/**`、`crates/omni-cli/**`、`assets/fonts/**` | 字形缓存、窗口、输入（平移/缩放/重置）；headless 导出、回归、bench 入口 | 先针对冻结接口 + 桩数据开发 |

W1 与 W2 同属 omni-core 但文件不重叠；`lib.rs` 与 `Cargo.toml` 仅主 agent 改。

### 阶段 P2 — 主 agent 串行集成
- 按依赖顺序（W2 → W1 → W3 → W4）把各分支整理成线性、独立可解释的提交，逐个跑全套检查后以指定日期提交到 main；不产生 merge commit。
- 集成后：端到端回归、实际窗口检查与两场景截图、release 基准、修复。

### 阶段 P3 — 并行审查（只读，可选）
- R1：对照 requirements A1–A12 独立审查代码与证据（不带本会话上下文）。
- R2：性能／确定性复现（重新跑 bench 与帧对比）。
主 agent 根据结论修复，修复另交提交。

## 5. Git 与日期
- 格式 `type(scope): imperative summary`，英文标题；实现与必要测试可同提交。
- 正式提交第 N 个：日期 = 2026-11-17 + (N−1) 天，`12:00:00+00:00`，只对该命令设置：
  `GIT_AUTHOR_DATE='2026-11-17T12:00:00+00:00' GIT_COMMITTER_DATE='2026-11-17T12:00:00+00:00' git commit -F msg.txt`
- 共 17 槽（11-17 … 12-03）。先验证后提交；不空提交、不预造。少于 17 不补；超过 17 后用真实当前时间。
- 不强推、不 amend 已推送提交、不改系统时间或全局 Git 配置。
- 每次提交后 `git log --format='%h %aI %cI %s'` 核对；在 `docs/reports/execution-log.md` 记录序号、指定日期、实际 UTC 开发／验证时间。

建议提交序列（可按实际调整）：1 准备包 → 2 design+ADR → 3 workspace/toolchain → 4 world/占用 → 5 camera → 6 frame/导出 → 7 可见性/遮挡 → 8 材质/配色 → 9 运动/碰撞 → 10 场景格式+空间测试场 → 11 窗口/字形 → 12 平移缩放重置 → 13 庭院／街景场景 → 14 端到端回归+非法输入+示例 → 15 基准与修复 → 16 文档/授权/CI/FFI 设计 → 17 验收报告与执行记录。

## 6. 每阶段检查
```
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --workspace --release
```
失败就修复，不删测试、不降标准。同一失败不无限重试，记入 tasks.md 后换路或报告。

## 7. 恢复与状态
- tasks.md 持续勾选并写证据、失败与下一步；上下文压缩后据此继续。
- 长任务用 `session_ledger_record` 记录 phase / next / worktree / 分支。

## 8. 交付物（完成条件）
- `docs/reports/acceptance.md`：A1–A12 各自 PASS/FAIL/BLOCKED、证据路径、命令、实际硬件、限制、后续工作。
- `docs/reports/performance.md`（原始样本 + median/p95/max + 三档分辨率对比 + 机器/字体/窗口/vsync 说明）、`docs/reports/execution-log.md`。
- 两场景窗口截图与 headless 字符帧；README 真实构建／运行／控制说明；THIRD_PARTY_NOTICES。
- GitHub 私有仓库链接与推送结果（或 BLOCKED 原因）。
- Rust 原型交付后停止；C++/Python 绑定与自由旋转留作下一阶段，不自主扩展。
