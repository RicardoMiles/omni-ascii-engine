# Kiro execution notes

核查日期：2026-12-03。本机观察到 kiro-cli 3.8.1、Kiro IDE 1.5.49；用户指定实际使用 Kiro Crew。

## Workspace steering
工作区根目录 `.kiro/steering/product.md`、`tech.md`、`structure.md` 是官方基础布局，三个文件使用 `inclusion: always`。根目录 AGENTS.md 存执行约定。它们是 Markdown；自定义 agent 的 JSON／Markdown 配置是另一种文件，不必把 steering 改为 agent JSON。
https://kiro.dev/docs/steering/
https://kiro.dev/docs/custom-agents/

## Kiro Crew handoff
创建项目专用会话，把 Project/cwd 设为本目录，再发送 KIRO-KICKOFF.md 的执行要求。先确认 agent 实际读取项目 steering 和 AGENTS.md。Crew 当前 UI 有 Set a goal、Approval mode、Conductor mode；以实际界面可用选项为准，不能把 IDE／CLI 的开关当作 Crew 已开启。

目标模式以 engine-delivery F1–F8 全部必需项有证据为总终点；阶段通过后继续，外部阻塞记录并推进独立工作。Conductor 可将任务分到独立会话，主会话负责验收；仅在当前版本支持并且不会丢失 cwd／规则的情况下使用。自动执行不是完成保证：额度、认证、权限和机器休眠仍可阻塞。保留任务状态和证据用于恢复。

## Other surfaces (reference, not the selected executor)
- CLI V3 本地会话：`/autonomous on` 会切到 Default agent 并启用命令 sandbox；保护无法确认则不启动。该模式不运行 declarative workflows。https://kiro.dev/docs/reference/slash-commands/
- IDE 新版有 Supervised、Accept file changes、Approve for me；旧 Autopilot 对应 Accept file changes，仍可能要求命令审批。https://kiro.dev/docs/ide/chat/autopilot/
- Web 的 Autonomous 开关用于从规划到 PR 的端到端执行，需要仓库可被云端访问；本地文件不会自动出现在云端。https://kiro.dev/docs/web/autonomous-mode/
- Headless CLI 要显式选择 harness 并配置权限；本任务用 Crew，不启动另一条竞争的 CLI 实现进程。https://kiro.dev/docs/cli/headless/

## Commit reference inspection
已通过用户 GitHub connector 读取 `RicardoMiles/the-last-human-workaround` 最近提交，且查看了 `bbff4b119e92d1e2e5d56e020e49cf76519ff494`，其实现和必要测试在同一个 feat 提交中。根目录 AGENTS.md 未找到；采用的是观察到的提交样式，不宣称有已读的正式提交规范。
https://github.com/RicardoMiles/the-last-human-workaround/commit/bbff4b119e92d1e2e5d56e020e49cf76519ff494
