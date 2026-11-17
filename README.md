# Omni ASCII Engine

通用、轻量的原生 ASCII 游戏引擎：三维世界状态 → 字符级空间计算 → 二维字符画面。

当前是 Kiro Crew 开发准备包，尚无引擎实现，不代表原型或性能已经完成。Kiro 开始开发后应更新本文，加入真实构建、运行、场景、控制和测试说明。

- 产品目标：[product.md](.kiro/steering/product.md)
- 技术约束：[tech.md](.kiro/steering/tech.md)
- 目录与架构：[structure.md](.kiro/steering/structure.md)
- 执行与 Git 约定：[AGENTS.md](AGENTS.md)
- 验收：[requirements.md](.kiro/specs/native-character-prototype/requirements.md)
- 任务：[tasks.md](.kiro/specs/native-character-prototype/tasks.md)
- 启动提示：[KIRO-KICKOFF.md](docs/KIRO-KICKOFF.md)
- Kiro 入口核查：[KIRO-RUNBOOK.md](docs/KIRO-RUNBOOK.md)

首轮交付 Rust 核心、固定斜视角、平移／缩放、两种场景、三维关系测试、桌面与无窗口输出。未来自由旋转、C++／Python 接入按阶段实现。
