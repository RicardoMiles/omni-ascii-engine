# Omni ASCII Engine — agent execution agreement

## Read first
完整读取 `.kiro/steering/product.md`、`tech.md`、`structure.md`，以及 `.kiro/specs/native-character-prototype/requirements.md` 和 `tasks.md`。Steering 是约束，spec 是本轮终点。用户明确授权 Kiro Crew 在本项目自主实现、测试、修复、分步提交，并创建对应 GitHub 仓库。不得将文档完成等同于引擎完成。

## Autonomous work
- 用户最新指定 Kiro Crew 中的 **claude-opus-5.5**，采用多 agent／多 session 并行。先在准备／编排会话确认理解，再由干净的执行会话读取本项目文件开工；子会话也应选择该模型并继承明确的项目路径与任务约束。模型不可用时明确报告，不默默换模型。
- 根目录：`/Users/puhonghan/Desktop/omni-ascii-engine`。首个动作检查项目目录、现有文件、Git 状态；不要在 Crew 默认 workspace 中实现项目。
- 首轮写简短 design.md，把任务变为可执行切片，然后连续实现—测试—修复，直到验收完成或遇到明确外部阻塞。常规算法、库、命名和目录选择可自主决定并记录，无需反复请求用户批准。
- 可用子 agent／子会话并行研究、实现独立模块和审查；主 agent 负责集成和验收。先约定公共类型与文件所有权。不要让多个 agent 同时编辑同一文件或共享 Git index。
- 需要并行写代码时用独立 git worktree／分支；集成者串行集成并分配正式提交日期。仅主集成者修改主分支。子 agent 不自行创建远端、分配历史日期或推送主分支。
- 优先成熟库。自研模块应有明确必要性和测试，不允许为赶进度用 ASCII 后处理替换原生字符管线。
- 任务状态、失败证据和下一步持续写入 tasks.md；遇到上下文压缩可以据此继续。资源／权限阻塞应报告，不能伪装完成；避免同一失败无限重试。
- 不修改项目外的用户文件或全局工具配置。使用现有认证；不导出密钥，不改变账号权限或采购服务。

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
- 核心必须有无窗口确定性验证；桌面效果必须运行并实际查看。GUI 无法检验时明确标记未验证。
- 交付 docs/reports/acceptance.md：每条验收的 PASS/FAIL/BLOCKED、证据路径、命令、实际硬件、限制和后续工作；附可运行入口及两场景截图／字符输出。性能按 release 测量，不凭直觉报告。
- 完成条件是 requirements.md 的必需项全部有证据。不能以“代码编译成功”替代空间关系／可复用性／性能验证。
- Rust 原型完成后先交付，C++/Python 绑定和自由旋转留作下阶段，不自主无限扩展。
