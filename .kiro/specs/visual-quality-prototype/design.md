# Design — implementation starting point

主集成者结合源码补充精确类型和文件所有权，随后立即实现，不停留在规划。

Scene/visual assets → three-dimensional hit per character cell → surface/material/light evaluation → CharacterFrame → glyph display. 不建立传统三维颜色帧。

1. 视觉资产与碰撞代理分离；扩展核心支持斜屋顶或其它非 AABB 轮廓。解析形状、复合形状或局部稀疏体素由实施者选最简合适方案，不全面重写，不测候选成本。
2. SurfaceHit 提供位置、朝向、对象／材质标识。材质在物体／世界坐标生成确定纹理，再选合法 ASCII glyph 和有限颜色。
3. 局部光用简单距离衰减和朝向响应；必要遮挡查询在几何／字符层完成。可用静态缓存，不引入复杂 PBR／路径追踪。
4. 角色用可复用三维部件／资产，固定步长驱动腿／臂／衣摆等可读姿态变化。保留未来自由相机语义。
5. 显示按实际窗口、DPI、字形比例适配，不顶部对齐后裁掉底部；相机缩放不改世界坐标。
6. 场景格式版本化，兼容旧数据或明确迁移。先冻结资产、材质、光源、查询和 schema 接口，再独立 worktree／文件所有权并行；共享类型与 Cargo 清单由主集成者维护。

首个里程碑立即查看三项能力输出并修复。按 V1–V9 验收；本轮不测成本／性能、不做性能研究分支。实质架构选择续写新 ADR。
