---
inclusion: always
---
# Technology stack

## Framework and languages
- Rust stable + Cargo workspace；记录实际工具链版本并锁定，提交 Cargo.lock。Rust 选择基于类型检查、所有权与编译反馈、原生性能和 AI 迭代流程；不把“Rust 天生是 AI 原生语言”作为技术事实。
- 采用自己的小型引擎核心，不依赖 Unity、Unreal、Godot 或全功能 3D 框架作为渲染前置步骤。
- C++ 为第二阶段绑定／集成入口，不维护平行的 C++ 渲染器；仅当具体 Rust 依赖／平台障碍有证据时，允许局部 C++ fallback，并记录 ADR。
- Python 为第三阶段脚本／工具入口，不在 Python 中执行逐字符热循环。Python 并非一概“性能差”，这里需要控制跨语言调用成本。

## Recommended libraries (implementation defaults)
- winit：窗口、输入、事件循环；softbuffer：将 CPU 生成的最终字形像素显示到窗口；fontdue：加载字体并缓存字形。最终字形显示所需的像素缓冲允许存在；禁止三维场景像素帧作为字符化输入。
- glam：向量／矩阵；serde + serde_json：版本化、可读的场景与帧格式；thiserror：库错误。只在实际需要时添加。
- 核心先使用简单容器和显式更新流程，不为一个原型引入完整 ECS 或异步运行时。先测量，再考虑并行和 SIMD。
- 选用执行时可用、相互兼容的稳定版本并锁定，不盲追最新版。先检查许可证、平台支持和依赖体积。优先复用成熟库；找不到合适方案才实现最小模块，附独立测试和理由。
- 第三方字体须随附授权；不可依赖开发者机器私有字体，也不可把下载来源不明的字体提交为可商用素材。

## Native character rendering contract
世界数据 → 相机／可见性计算 → 字符单元深度及材质求值 → CharacterFrame → 显示后端。

- CharacterFrame 是首要渲染产物：网格尺寸，每格 ASCII glyph、前景／背景色；调试输出包含深度和对象 ID。空格是合法空单元。
- 今晚可从轴对齐实体／稀疏体素和字符材质开始。直接在字符格分辨率上做投影、深度竞争或相交查询，不建立传统三维场景颜色帧。算法选择须在 design.md 说明。
- 每字符格射线／相交是可用实现选项，绝非强制“光线追踪引擎”；以最小可靠、可测方案为准，不引入路径追踪。
- 世界采用右手系、Z 向上，XY 为地面，明确单位；相机 basis、投影与显示字符宽高比独立。缩放改变可见世界范围，不修改世界／碰撞坐标。
- 固定 simulation timestep；渲染时间与模拟时间解耦。相同输入、种子和步数产生相同字符帧；浮点边界采用明确容差与稳定遮挡 tie-break。
- 深度／遮挡按三维位置求解，不仅按绘制顺序或地面 Y 排序。为桥面／桥下及重叠实体提供测试。
- 字符选取可以依据表面方向、材质和解析光照；不可读取传统三维颜色帧再映射字符。
- 显示后端不参与世界逻辑；核心必须不创建窗口即可测试。

## Performance and constraints
- 原型默认 160×90 字符格、固定随机种子；字符格分辨率与窗口像素分辨率分别配置。
- 初始工程目标（建议默认值，不是已有性能事实）：release、约 1,000 个简单空间实体、160×90，核心模拟＋字符生成 p95 ≤16.7ms；完整窗口帧 p95 ≤33.3ms；RSS ≤256MiB。记录硬件、系统、字体、窗口分辨率、对象数、可见数、采样方法。未达标必须明确报告并定位，不能通过改小场景隐瞒失败。
- 不要求独立显卡；CPU 路径必须成立。操作系统显示合成仍可能使用 GPU，不能把这宣传为系统完全不使用 GPU。
- 每字符内存可控；限制场景尺寸、实体数量与无效值；渲染热循环避免不必要分配。
- 今晚不调用付费生成 API、不采购资源、不引入强制联网运行依赖。

## Development tools
Cargo、rustfmt、Clippy、Rust tests、Git、GitHub CLI；有需要再添加 Criterion 或基准工具。使用 release 构建测量性能；测试覆盖真实风险而非逐行复写实现。

## Future interfaces
先稳定核心 Rust API；后续 C ABI + C++ wrapper，显式所有权／错误／版本化，禁止 panic 穿越 FFI；再考虑 PyO3/maturin 或等效 Python 包装。今晚只记录边界设计，不做空壳绑定来声称兼容。

## Sources checked 2026-12-03
- https://github.com/rust-windowing/winit
- https://github.com/rust-windowing/softbuffer
- https://github.com/mooman219/fontdue
