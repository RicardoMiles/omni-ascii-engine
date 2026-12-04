# Omni ASCII Engine — agent execution agreement

## User model override — 2026-12-04

User explicitly requested the 1x model to reduce usage. Use **auto (1.0x credit multiplier)** for this project's conductor and all existing implementation/review workers. This supersedes the previous mandatory claude-opus-5.5 requirement and the IAM model gate; do not apply the change globally to unrelated projects. Auto is provider routing, not a guaranteed specific model or token reduction. Continue existing worktrees and preserve unfinished edits; no duplicate workers. Prioritize actual implementation and targeted validation, avoid repeated unchanged polling/full-suite reruns. Quality acceptance remains F1–F8/B1–B6; no performance/cost benchmarking. Do not purchase credits or enable overages.

## Read first
完整读取 `.kiro/steering/product.md`、`tech.md`、`structure.md`，以及 `.kiro/specs/README.md` 指向的当前规格。当前处于对齐阶段时先读 alignment.md；进入实现后读取该轮 requirements.md、design.md、tasks.md。Steering 是稳定目标和约束，阶段 spec 是里程碑；总终点以 engine-delivery/requirements.md 的 F1–F8 为准。用户明确授权 Kiro Crew 在本项目自主实现、测试、修复、分步提交，并创建对应 GitHub 仓库。不得将文档完成等同于引擎完成。

## Autonomous work
- 用户最新指定 Kiro Crew 中的 **claude-opus-5.5**，采用多 agent／多 session 并行。先在准备／编排会话确认理解，再由干净的执行会话读取本项目文件开工；子会话也应选择该模型并继承明确的项目路径与任务约束。模型不可用时明确报告，不默默换模型。
- 根目录：`/Users/puhonghan/Desktop/omni-ascii-engine`。首个动作检查项目目录、现有文件、Git 状态；不要在 Crew 默认 workspace 中实现项目。
- 在当前轮执行范围已明确后写简短 design.md，把任务变为可执行切片，然后连续实现—测试—修复，阶段验收后立即进入下一工作包，直到总目标 F1–F8 达成；外部阻塞时推进可独立工作并记录证据。常规算法、库、命名和目录选择可自主决定并记录，无需反复请求用户批准。
- 可用子 agent／子会话并行研究、实现独立模块和审查；主 agent 负责集成和验收。先约定公共类型与文件所有权。不要让多个 agent 同时编辑同一文件或共享 Git index。
- 需要并行写代码时用独立 git worktree／分支；集成者串行集成并分配正式提交日期。仅主集成者修改主分支。子 agent 不自行创建远端、分配历史日期或推送主分支。
- 优先成熟库。自研模块应有明确必要性和测试，不允许为赶进度用 ASCII 后处理替换原生字符管线。
- 任务状态、失败证据和下一步持续写入 tasks.md；遇到上下文压缩可以据此继续。资源／权限阻塞应报告，不能伪装完成；避免同一失败无限重试。
- 不修改项目外的用户文件或全局工具配置。使用现有认证；不导出密钥，不改变账号权限或采购服务。

## Current iteration and historical instructions
- 当前轮以 `.kiro/specs/README.md` 为入口；2026-12-03 用户已接受视觉方向，要求文档定稿后通过 Kiro Crew 直接执行当前 visual-quality-prototype。
- 第一轮规格、handoff、验收与执行记录保留为历史证据，不再充当当前任务队列。不重建已有仓库／workspace，不自动照搬旧 worker 分工。
- 17 个历史提交日期槽已在第一轮耗尽（见 execution-log.md）。新提交按实际当前时间，不从 11-17 重新起算，不重写已发布历史。
- 下一轮验收、日志和画面证据存入 `docs/reports/visual-quality-prototype/`，不覆盖第一轮报告。实际启动前以当前 Git／远端状态为准，不把历史远端阻塞当成现状。

## Git and GitHub bootstrapping
1. 在这里初始化本地 Git（`git init -b main`），仅在尚无仓库时执行。保留本准备包为第一项真实改动，先审阅后提交。
2. 使用已配置的 Git 身份，不编造作者。确认当前 GitHub 用户及远端不存在后，创建 `omni-ascii-engine` 私有仓库，绑定 origin 并推送；预期 owner 为 RicardoMiles，以实际账号核对。若同名仓库已存在先读状态，不覆盖。认证阻塞时继续本地开发并报告远端待办。
3. 主分支保持可运行。每个独立、可解释、可回滚的逻辑改动完成相应验证后即提交，不把整晚成果堆成一个提交，也不对每次保存／每一行建立提交。
4. 不强推、不重写已有历史、不 amend 已发布提交。修复另交 commit。远端创建／推送的失败不能丢掉本地成果。

## Commit style
参考仓库：`https://github.com/RicardoMiles/the-last-human-workaround`。
已检查的实例：`feat(codex): add cloud project local unlink helper`、`docs(cases): add Codex cloud project local error persistence workaround`、`docs: add Windows PPTX Maker case and PowerShell workaround`。

采用 `type(scope): imperative summary`，scope 可省略。type 常用 feat/fix/docs/test/refactor/perf/build/ci/chore；标题英文、具体、简洁。按行为／目的拆分，相关实现与其必要回归测试可以同一提交。必要时正文说明原因及验证。该规则依据实际提交样式归纳，不声称参考仓库有正式 AGENTS.md（读取该路径为 404）。

## User-requested commit dates
- 用户明确要求为本项目新提交指定日期：从 **2026-11-17** 开始，按正式提交顺序每天一个，直到 **2026-12-03**（本轮“今天”，Europe/London，期间为 +00:00），共有 **17 个日期槽**。
- 必须先真正完成、验证改动，再提交；不预造提交、空提交或虚构工作。日期仅是用户指定的历史排列，不代表实际开发发生于该日。
- 对第 N 个正式提交使用 2026-11-17 加 N-1 天，统一 12:00:00 +00:00；同时设置仅本次命令的 GIT_AUTHOR_DATE 与 GIT_COMMITTER_DATE。不要改系统时间或全局 Git 配置。
- 初始可执行示例：`GIT_AUTHOR_DATE='2026-11-17T12:00:00+00:00' GIT_COMMITTER_DATE='2026-11-17T12:00:00+00:00' git commit -F /path/to/message.txt`。之后逐个加一天，不能每次复用此日期。
- 集成者在 docs/reports/execution-log.md 记录实际 UTC 开发／验证时间、提交序号及指定日期。提交后用 `git log --format='%h %aI %cI %s'` 核对。
- 如成果少于 17 个合理切片，不用空提交补齐；如超过 17 个切片，后续按实际当前时间正常提交，不伪造未来日期。两者都在最终报告说明。这是处理日期槽耗尽的默认规则。
- 并行分支不各自从 11-17 起算。集成后正式线性历史才消耗日期槽；避免 merge commit 意外多占一个日期。需要临时分支提交时用真实时间，主集成者可 squash 尚未发布的任务分支；不重写已发布历史。

## Validation and delivery
- 代码改动运行相应测试；阶段完成运行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test --workspace`、`cargo build --workspace --release`。发现失败应修复，不能删测试或降低要求来伪装通过。
- 核心必须有无窗口确定性验证；桌面效果必须运行并实际查看。视觉质量、连续运动和真实输入分别验收。GUI 无法检验时标为 BLOCKED／未验证，不用自动测试或脚本输入冒充实际键鼠体验。
- 交付当前轮报告目录的 acceptance.md：每条验收的 PASS/FAIL/BLOCKED、证据路径、命令、实际硬件、限制和后续工作；附可运行入口及两场景截图／字符输出。本轮性能标为 NOT MEASURED，不做成本／性能测量，不凭直觉报告效率优势。
- 阶段完成条件是对应 requirements 有证据；总完成条件是 engine-delivery F1–F8 全部满足。不能以编译成功替代空间关系、视觉质量、可复用性或真实语言调用验证。性能不测量。
- 用户最新明确把可用 C++/Python 接口与真实示例纳入总范围，均调用同一 Rust 核心。自由旋转 UI、完整游戏仍后置。旧阶段停止条件不阻止后续工作。

## Current round override
用户明确要求本轮不测成本：不运行 benchmark／profiling／帧率／RSS 采样，不要求性能报告和数值门槛。保留必要测试、release 构建和静态／连续视觉校验，不删除已有正确性测试。按当前 V1–V9 交付，三项能力探针是首个里程碑，不是全部完成条件。

## Continuous delivery override — 2026-12-03 21:16 UTC
总督工持续目标已开启；每四小时检查仅为兜底，阶段完成立即验收和续派。旧 V1–V9 和三项探针不是总终点。主控沿用 chat-16-1796323599 与现有 workers/worktrees，先核对状态，禁止重复派工。总督工拥有 steering/spec 入口与路线图，主集成者拥有实现设计、公共接口及串行 Git 集成；每次更新明确移交文件所有权。
当前目标：参考视觉质量 + Rust/C++/Python 同核心实际运行证据，详见 `.kiro/specs/engine-delivery/`。不得降低质量标准、伪造参考观察或以空绑定收工。
比赛截止 2026-12-04 22:00 Europe/London；尽早记录稳定 commit/tag 与可运行演示/录屏材料入口，开发分支不能破坏唯一交付版本。无自动参赛或公开仓库授权。Go Mode 不等于安全审批授权，审批超时必须如实记录，不能自改 Trust。

## Latest coordination override — 2026-12-04
用户在 08:00 一次性复核后又明确要求恢复连续总督工、修改 steering 并继续施工；此最新指示覆盖此前停止监督安排。阶段完成立即验收／续派，四小时调度只是兜底。automation omni-ascii 已由协调会话重建，配置核实 ACTIVE、每四小时、目标本总督工会话；不能重复创建或改成一次性。只有用户明确暂停／取消或总目标实际验收完成才停止。Codex 的独立 goal 工具本次仍返回 paused，恢复未核实；不得用本文或 heartbeat ACTIVE 冒充 goal 状态。用户最新指示已撤回停止工作的要求，本轮工作继续。项目总控及子会话 Trust 已获用户明确授权并实际设置，不重复询问、不扩大到无关项目或全局 YOLO。
用户新增第二参考 Case B（车辆／跟随伙伴），详见 `.kiro/specs/engine-delivery/case-b-vehicle-follow.md`。在当前必要集成／缺陷修复的自然边界纳入工作，不取消已有任务、不重复启动 workers、不破坏 demo-vq-6；保持 Case A 和 Rust/C++/Python 同核总目标。本说明优先于上面的历史调度状态。

## Latest publication and stop override — 2026-12-04

用户已取消本会话定时任务并要求限时收工；demo-vq-9 于约 21:07 London 封存，Kiro monitor/worker 已停止。历史持续施工、四小时调度条款不再授权重启。用户随后明确授权将封存版本合入并推送 main、将 main 设为 GitHub 默认分支、将仓库设为 public，并选择 Apache-2.0。此授权覆盖历史私有仓库／未授权公开条款，仅限本仓库。原创代码、示例和原创场景／模型采用根目录 LICENSE；第三方组件维持自身许可。发布收尾不重启引擎功能开发，不改动既有稳定 tags。
