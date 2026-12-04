# Tasks — visual quality prototype

Status: RESUMING EXISTING WORKERS (2026-12-03 21:16 UTC). Owner: Kiro Crew main integrator. Prior approvals timed out; no implementation commit yet. This is a milestone under engine-delivery, not the final stop.
用户已授权执行；本轮不做成本／性能测量。

- [x] T0 读取 AGENTS、steering、当前全部 spec 与 kickoff/handoff；核对 cwd／Git／模型，审阅准备文档并提交（若已提交不重复），写实际开始记录。
  Done 2026-12-03 21:22 UTC by integrator chat-17 (claude-opus-5.5): prep pack commit 7e0ad4e on main (real time). Log: docs/reports/visual-quality-prototype/execution-log.md.
- [ ] T1 补充设计、冻结接口与文件所有权；修复画幅／DPI／窗口裁切。
  Interface freeze DONE (commits 21:30:32–21:31:41 UTC): design.md §1–§11 (contracts, ownership §9, R2a checkpoint §10, review answers §11), ADR 0005/0006, compiling stubs in omni-core/omni-scene/omni-ffi; fmt/clippy/tests green, v1 goldens untouched. Commits: see execution log. Window/DPI fit: wt/vq-display commits integrated as 5c7bcbe, c1ee7c8, 24bc270, 5f7ffe6 (stage improvement; V6 and real input not PASS).
  Next: dispatch wt/vq-core, wt/vq-content, wt/ffi-cpp, wt/py per design §9; merge R2a first.
- [ ] T2 非方块资产、表面变化材质、照亮周围的灯；必要正确性测试；实际看探针输出并修复。
- [ ] T3 原创暗色／暖光环境＋可辨认行走角色；完善构图、纹理与明暗层次。
- [ ] T4 第二布局复用、旧场景／遮挡／确定性回归；窗口和输入操作检查。
- [ ] T5 实际看全景、近景、灯开关／遮挡对照、至少 10 秒连续运动；记录参考差距并修复显著问题。
- [ ] T6 fmt、clippy、workspace tests、release build；V1–V9 证据；更新运行说明与日志，分步提交／发布状态如实报告。

每项填写提交、命令、证据；失败记原因与下一步。上下文压缩从本文恢复。不运行 benchmark／profiling／帧率／RSS 采样，不增加性能门槛。
