---
inclusion: always
---
# Project structure

## File organization
以下是目标结构，按实际实现创建目录，不预先堆积空项目。

```text
.kiro/steering/              # 长期产品、技术、架构约束
.kiro/specs/README.md        # 当前阶段、当前规格路径与执行状态
.kiro/specs/native-character-prototype/  # 第一轮历史规格，保留验收依据
.kiro/specs/visual-quality-prototype/    # 视觉质量阶段里程碑
  alignment.md              # 已确认方向和后置项
  requirements.md           # 本轮验收条件
  design.md                 # 能力小样后写算法、数据结构与取舍
  tasks.md                  # 可执行任务、证据、失败及下一步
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
assets/models/              # 按实际格式加入可复用视觉资产与来源说明
assets/fonts/               # 可再分发字体与许可证
examples/                   # 对外 Rust API 的小型使用样例
docs/adr/                   # 有意义的架构决策及原因
docs/reports/               # 第一轮历史报告
  visual-quality-prototype/ # 下一轮独立验收／执行记录与画面证据；本轮不测性能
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

## Iteration and evidence ownership
- Steering 保存长期目标与不可违背的边界；当前轮的具体内容、数值门槛和停止条件放 spec，避免把一次性场景要求写死为引擎规则。
- 新一轮独立建 spec 和 reports 子目录，不覆盖旧轮结果，不把旧截图或旧 benchmark 当作新实现证据。当前入口由 `.kiro/specs/README.md` 明确标识。
- 视觉资产与场景布局分开组织；资产不直接依赖某场景名。格式变更需版本／迁移策略，继续验证已有空间关系场景。
- 下一轮并行工作先冻结视觉资产、字符材质、可见性查询和显示接口；公共类型与清单由主集成者负责。拆分任务按实际文件所有权，不照搬首轮分工表。
- 截图／录像与性能原始样本放当前轮 reports 中的明确子目录；大型媒体控制体积。临时试验放 `.local/`，最终证据不得只存在于被忽略目录。

## Continuous delivery layout
`.kiro/specs/engine-delivery/` 定义总 requirements/design/tasks；`docs/ROADMAP.md` 指明阶段、依赖、所有权和稳定版。视觉阶段继续原目录，不迁走正在执行的任务。新验收汇总到 `docs/reports/engine-delivery/` 并链接原始阶段证据。
绑定建议 `crates/omni-ffi/`、`bindings/cpp/`、`bindings/python/`、`examples/{rust,cpp,python}/`，按实际需要创建，不做空目录交付。共享 Cargo/schema/API 归主集成者；绑定 worker 不并发改共享清单。语言示例复用 assets/scenes，不复制核心算法。

Case A／Case B 的场景和资产保留在同一 assets 树；Case B 的证据放 `docs/reports/engine-delivery/case-b/`，规格见 `.kiro/specs/engine-delivery/case-b-vehicle-follow.md`。跟随行为属于复用公共状态／输入接口的样例控制模块，不塞入字符渲染循环。当前已有 workers 按任务所有权续用，集成者串行提交协调文档和实现；不要因本次更新重建仓库或覆盖他人未提交代码。
