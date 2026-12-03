# Execution handoff — visual quality prototype

2026-12-03 第二轮。项目 /Users/puhonghan/Desktop/omni-ascii-engine。
用户接受建议并要求定稿后经 Kiro Crew 直接执行，明确取消本轮成本测量。
当前入口 .kiro/specs/README.md；视觉阶段条件 V1–V9，任务 T0–T6；总条件 engine-delivery F1–F8。第一轮 spec／报告仅为历史，不重做初始化与日期槽。

## First actions
核对 Git／cwd，读取 AGENTS、steering、当前 spec、KIRO-KICKOFF。准备包可能未提交，先审阅后按实际时间提交，不丢弃。
确认 claude-opus-5.5 模型可用；主集成者写实际执行日志。查现有 worker／进程避免重复派发，冻结接口后实现。

## Roles
主集成者负责共享 API/schema/Cargo、tasks／验收／日志、串行集成和提交。
核心 worker 负责几何／SurfaceHit／材质／光照与测试；显示 worker 负责窗口／DPI／输入和连续输出；内容 worker 在 schema 冻结后负责可复用原创资产、环境和角色姿态。
独立审查只查原生管线、正确性和实际视觉证据，不派性能测量任务。
各 worker 独立 worktree／分支，显式项目路径、模型、文件所有权、spec、停止条件；不共享 Git index。

## Visual direction
探针先出图并查看，再完善小型可玩样板。参考 https://www.instagram.com/reel/Df_JH2FhK_G/ 的细密字符、轮廓、明暗与冷暖，资产原创。
不能只交 P/Y 字符块角色、单字符重复材质、或只有灯具自己变黄的假照明。

## No performance task
不跑 benchmark／profiling／帧率／RSS 采样，不要求 performance.md，不继承 30/60fps／256MiB 门槛。性能 NOT MEASURED、低配未验证。正常测试与可交互性必要修复继续。

## Finish
当前轮报告／原始帧／连续证据在 docs/reports/visual-quality-prototype/。V1–V9 逐项实际证据；真实键鼠与脚本分开写。四项 Cargo 检查。
新提交真实时间，沿用英文 conventional commits；远端按实际报告。三项探针不代替完整样板交付。

## Expanded continuous assignment — 2026-12-03 21:16 UTC
立即续用现有总控 chat-16-1796323599 和 workers，不新建重复任务。读取 `.kiro/specs/engine-delivery/`、`docs/ROADMAP.md`。完成视觉阶段后继续参考差距修复，接口冻结后并行真实 C++/Python 绑定与示例；不能把派发、三项探针或 V1–V9 当总完成。四小时仅兜底，完成一项立即验收/续派。
保留不测性能/成本决定。总督工维护 steering/总 spec/路线图；集成者冻结 ABI/所有权并串行集成。比赛截止 2026-12-04 22:00 Europe/London，尽早保留稳定版本/演示入口；不自动参赛或公开私库。工具审批超时记 BLOCKED，不能自行降低安全设置。
