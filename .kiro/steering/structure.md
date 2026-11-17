---
inclusion: always
---
# Project structure

## File organization
以下是目标结构，按实际实现创建目录，不预先堆积空项目。

```text
.kiro/steering/              # 长期产品、技术、架构约束
.kiro/specs/native-character-prototype/
  requirements.md           # 本轮验收条件
  design.md                 # 实现前写清算法、数据结构与取舍
  tasks.md                  # 实际任务和证据，持续更新
AGENTS.md                   # 自主执行、Git 和协作约定
Cargo.toml                  # workspace 与共享依赖
Cargo.lock
rust-toolchain.toml
crates/
  omni-core/src/            # world, camera, simulation, collision, renderer, frame
  omni-scene/src/           # 数据格式、验证、加载；依赖 core
  omni-desktop/src/         # 字形缓存、输入、窗口、显示；依赖 core/scene
  omni-cli/src/             # 无窗口导出、回归、性能入口；依赖 core/scene
assets/scenes/              # 独立场景数据
assets/fonts/               # 可再分发字体与许可证
examples/                   # 对外 Rust API 的小型使用样例
docs/adr/                   # 有意义的架构决策及原因
docs/reports/               # 验收、性能、实际执行记录
docs/                       # 上手、开发、交接说明
```

## Boundaries
- 核心不知道文件系统、窗口库、终端、Python 或 C++。依赖只能向核心流动，无循环。
- 先在 omni-core 内按模块组织；只有独立依赖／接口的职责才拆 crate。
- 场景通过公共 API／数据加载，禁止以场景名称触发核心特殊分支。
- 测试：纯逻辑单元测试贴近模块；外部 API 集成测试放各 crate 的 tests/；固定帧夹具放明确 fixtures/。
- 新后端消费同一 CharacterFrame；新绑定调用同一核心。后续自由相机不需要重写世界格式。

## Naming and imports
- Rust 按社区惯例：文件、模块、函数、变量 snake_case；类型／trait PascalCase；常量 SCREAMING_SNAKE_CASE。
- crate/package 用 omni-*；Rust import 用 omni_core 等 snake_case 名称。
- 同 crate 用 crate:: 明确路径，跨 crate 只导入公开 API；公共代码不用通配符导入，不通过相对文件 include 绕过边界。
- 默认 private；必要才 pub(crate)，外部 API 才 pub。公共 API 写 rustdoc 与可运行示例。
- 文档／提交用清晰语言；代码标识符和提交标题用英文，产品 steering 允许中文。
- 不引入未使用的抽象层、插件系统、通用事件总线或空 C++/Python 子项目。

## Architectural decisions
较大决定记入 docs/adr/NNNN-short-title.md：背景、决定、替代方案、代价、验证方法。初始应涵盖字符原生管线、世界表示与遮挡算法、显示后端、后续 FFI 边界。小重构无需 ADR。
