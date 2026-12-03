# Implementation tasks

所有项初始未完成。Kiro Crew 开始后更新勾选、具体检查与证据，不能只把此表当作已经实现的声明。

- [x] 读取所有 steering/spec；确认项目 cwd、工具链、Git/GitHub 身份；初始化本地 Git 与私有远端，提交准备文档。
  证据：commit #1；rustc 1.95.0；Git 身份 Ricardo Pu；gh 用户 RicardoMiles；私有仓库已创建。main 发布被 Crew 策略拦截，改发布到 origin/integration（见 docs/reports/execution-log.md）。
- [x] 写 design.md 和必要 ADR；明确世界表示、坐标、相机 basis、字符级可见性算法、CharacterFrame 与模块依赖。
  证据：.kiro/specs/native-character-prototype/design.md；docs/adr/0001–0004。
- [x] 建 Cargo workspace、工具链锁定、基础检查入口。
  证据：commit #3；rust-toolchain.toml 锁 1.95.0；Cargo.lock 已提交；四 crate；冻结接口（types.rs/error.rs/各模块桩 + tests/api_shape.rs）；fmt/clippy/test/release 全绿（2026-12-03 05:24 UTC）。
- [x] 实现世界／空间占用／对象 ID 与验证。
  证据：commit #4 39ee85b（W2）；tests/sim_world.rs。
- [x] 实现相机投影及字符宽高比处理。
  证据：commit #6 39d4578（W1）；tests/render_camera.rs。
- [x] 实现字符帧类型、文本／JSON 导出。
  证据：commit #7 41d2b58（W1）文本导出；JSON 导出由 e2e serde_json_export_has_every_cell 与 omni-cli --format json 覆盖。
- [x] 实现字符级可见性／深度，加入三维遮挡夹具。
  证据：commit #8 a8f76ee（W1）；tests/render_occlusion.rs（前后互换、同 XY 不同 Z、桥上/桥下、相交/边界）。
- [x] 实现字符材质、配色及必要的简单明暗。
  证据：commit #9 b66fd2d（W1）；tests/render_material.rs。
- [x] 实现固定步长运动和最小三维碰撞。
  证据：commit #5 970c168（W2）；tests/sim_motion.rs（桥下通行、矮墙上方、分离、确定性）。
- [x] 实现场景格式／加载，完成空间验证场景。
  证据：commit #10 44d124e（W3）；assets/scenes/spatial-test.json；crates/omni-scene/tests/scene_*.rs。
- [x] 接入窗口、字形缓存、输入和显示。
  证据：commit #11 7a7695d、#12 4e7ba98（W4）；JetBrains Mono（OFL，assets/fonts/）。
- [x] 完成平移／缩放／重置与实际窗口检查（脚本驱动；真人键盘/滚轮未验证）。
  证据：#12 输入；2026-12-03 实际打开窗口并用 --input-script 导出 docs/reports/screenshots/{spatial-test,courtyard}-{home,pan,zoom,reset}.png。screencapture 被拒（could not create image from display，无屏幕录制权限）。真实键盘输入：未验证（无人按键）。
- [x] 用相同核心加载原创庭院／街景，完成第二场景。
  证据：commit #13 7dfb168（W3）；assets/scenes/courtyard.json、bench-1000.json + 生成器。
- [x] 完成端到端回归、非法输入与公共 API 示例。
  证据：commit #14；crates/omni-scene/tests/e2e_frames.rs；golden 在 crates/omni-scene/tests/golden/；examples/render_scene.rs。
- [x] 做 release 基准，定位并修复性能／正确性问题，记录结果。
  证据：commit #15；docs/reports/performance.md + docs/reports/bench/。160×90/1000 实体：核心 p95 0.375 ms（PASS ≤16.7）；完整窗口帧 p95 12.67 ms（PASS ≤33.3）；峰值 RSS 166.5 MiB（PASS ≤256）。未发现需修复的性能问题；低端机器/Windows/Linux 未验证。
- [x] 完善上手说明、第三方授权记录、CI（适合现有平台能力）及后续 FFI 设计。
  证据：commit #16；README.md；THIRD_PARTY_NOTICES.md；.github/workflows/ci.yml（仅手动触发，未运行）；ADR 0004。同提交修复审查 D1（扫掠碰撞，sim_motion 回归测试）、D2（MAX_RAY_TESTS，tests/e2e_render_budget.rs）、getrusage RSS、omni-cli --move；基准重测。
- [x] 完成验收报告、真实执行记录、Git 日期核验及远端同步；交付可运行命令与证据。
  证据：commit #17；docs/reports/acceptance.md；docs/reports/execution-log.md；origin/integration 已同步。BLOCKED：远端 main 需本人发布（Crew 策略）。

以上是建议的 17 个逻辑切片，不是伪造 17 天工作；可按依赖和实际成果调整。不要为了日期数量把未完成／不相关内容拼成提交。每项可以包含自己的必要测试，修复按实际需要另交。

## Progress / blockers
- 2026-12-03 P0：Git、远端、design/ADR 完成；workspace 与冻结接口完成（commit #3）。P1 四分支已接受并按槽位 #4–#13 集成；#14 端到端完成。#15 基准完成；#16 审查修复与文档完成；#17 验收报告完成。Rust 原型交付，C++/Python 与自由旋转留待下一阶段。
- BLOCKED（需本人）：远端 main 发布被 Crew 策略拦截；历史发布到 origin/integration。所有性能与运行结果待测。
