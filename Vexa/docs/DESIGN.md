# Vexa 设计规格 v0.1

Vexa = Next version-GameLayer。游戏专用的保留模式 UI 框架，Rust + wgpu，设计参照 UE5 Slate，但不照搬其 C++ 语法。

## 1. 目标与非目标

目标：

- 一套可用于游戏内 HUD、菜单、设置页的 UI 框架，性能与可定制性优先。
- 保留模式控件树，控件持有跨帧状态（hover、滚动、输入、动画）。
- 声明式、可组合的控件 API，样式与逻辑分离。
- 逻辑点坐标系 + 全链路 DPI 缩放。
- 独立 workspace 开发，后续以 path 依赖接入 engine，与引擎共用 wgpu 25。

非目标：

- 不做编辑器级 DCC 控件（属性矩阵、树形表格、节点编辑器）。
- 不复刻 Slate 的 C++ 宏与反射体系。
- 不依赖 Amiki2D、egui、ImGui。
- 第一阶段不做多窗口、多视口、UI 线程分离。

## 2. 分层

| crate | 职责 | 依赖 |
|---|---|---|
| `vexa-core` | 几何、颜色、布局、控件树、绘制列表、事件路由 | 无（纯 CPU） |
| `vexa-text` | 字体加载、shaping、断行、字形图集 | cosmic-text |
| `vexa-wgpu` | 绘制列表 → wgpu 管线、批处理、图集上传 | wgpu 25 |
| `vexa-winit` | 窗口、Surface、事件循环、IME、DPI | winit 0.30 |
| `vexa-demo` | 示例程序与视觉基准 | 以上全部 |

纪律：core 不依赖 wgpu/winit；渲染后端只消费 `DrawList`，不反向依赖控件。

## 3. 核心对象

### 3.1 模式组合（保留 + 声明 + 立即 + 增量）

Slate 不是单一模式，而是四层叠加：

- **保留模式**：`SWidget` 树长期存活，hover/focus/scroll 状态挂在控件上。
- **声明式构建**：`SNew` / `SAssignNew` 只是构建期的声明写法，不要求每帧重建。
- **立即模式绘制**：`OnPaint` 每帧产出 draw element 列表，不保留 GPU 状态。
- **增量失效**：`Invalidation Panel` + Slate Attribute + Layout Cache，只重跑脏子树。

Vexa 采用同一套组合：

| 层 | Vexa 实现 |
|---|---|
| 保留 | `UiTree` arena、`Widget` 实例跨帧存活 |
| 声明 | `Binding<T>` / `CachedBinding<T>` 数据绑定，外部状态变化由 `poll()` 自动发现 |
| 立即 | 每帧重建 `DrawList`，后端只消费命令，不持有 UI 状态 |
| 增量 | 节点 `layout_dirty` + `last_constraints`，约束未变且子树干净时 measure 直接复用 |

后续第 2 层会扩展为 `Element` / `View` 描述树：每帧（或按需）声明期望结构，按 `StateKey` 与现有树对齐，交互状态存入 `StateStore`。控件对象仍然保留，不做全量重建。

### 3.2 核心类型

- `WidgetId`：arena 索引，稳定、可复制、无引用计数。
- `UiTree`：`Vec<WidgetNode>` + root，节点持有 `Box<dyn Widget>`、子节点、布局结果、裁剪链。
- `Widget` trait：四个阶段，全部由树驱动器调用，控件之间不互相持有引用。

```rust
trait Widget {
    fn layout_spec(&self) -> LayoutSpec;
    fn measure(&mut self, constraints: Constraints, children: &[Size], ctx: &mut MeasureCtx) -> Size;
    fn arrange(&mut self, rect: Rect, children: &[Size], ctx: &mut ArrangeCtx) -> Vec<Rect>;
    fn paint(&self, rect: Rect, ctx: &mut PaintCtx);
    fn event(&mut self, ev: &UiEvent, ctx: &mut EventCtx) -> EventResponse;
}
```

借用策略：每个阶段只借出当前节点，把 `layout_spec` 以 `Copy` 值取出，递归子节点时释放借用。这样无需 `RefCell`、无需 unsafe，也不会出现 Slate 那样的裸指针递归。

### 3.3 外观与皮肤

原则：**控件不内置视觉**。框架只提供行为、布局、状态机、命中与基础外观接口，具体长什么样由项目/游戏 UI 设计者提供。

- 控件职责：measure / arrange / 交互状态 / 事件 / 命中，不包含任何颜色、圆角、描边、图标。
- 外观扩展点：
  - `ButtonSkin::paint(rect, state, ctx)`
  - `CheckboxSkin::paint(rect, state, checked, ctx)`
  - `SliderSkin::track_rect(bounds)` + `paint(rect, state, value, ctx)`
- `InteractionState` 统一为 `Normal / Hovered / Pressed / Disabled`，由控件计算后传给皮肤。
- 框架自带 `PrimitiveButtonSkin`、`PrimitiveCheckboxSkin`、`PrimitiveSliderSkin`：只使用中性色的基础几何，仅用于无设计资源时跑通流程。
- `Theme` 不属于框架，放在项目层（demo 的 `theme.rs`）。设计者可以用主题 token、图片、九宫格、动画实现自己的 Skin。
- 设计者可以完全替换 Skin，不修改控件代码；后续会支持从 RON/JSON 加载数据驱动 Skin（九宫格、状态图、字体样式）。

## 4. 布局

三阶段：

1. **measure**：自顶向下传 `Constraints`，自底向上回 `Size`。父容器先算出每个子的约束，再汇总子尺寸得到自身 desired size。
2. **arrange**：自顶向下写 `Rect`。父容器返回每个子的最终矩形，框架递归。
3. **paint**：自顶向下生成 `DrawList`，父先画背景、子后画（后绘制者在上）。

内置布局：

- `Column` / `Row`：主轴顺序排列，支持固定、百分比、`flex` 拉伸、间距、交叉轴对齐。
- `Stack`：Z 轴叠放，九宫格锚点。
- `Padding` / `Sized` / `Expand` / `Align` / `Scroll`。
- 约束语义与 Flutter/Slate 一致：`Constraints { min, max }`，父约束收紧后子不可越界。

## 5. 失效与更新

- `Dirty { layout }`：布局输入变化。触发条件：树结构变化、尺寸/文本变化、DPI 变化。
- `Dirty { paint }`：仅视觉变化。触发条件：hover、按下、滚动、动画。
- 标记时沿 parent 冒泡，驱动器每帧检查根标记，决定是否重跑 measure/arrange 或只重跑 paint。
- 首版允许 `mark_all_layout()` 兜底，逐步收紧。

## 6. 事件路由

- 命中测试：自顶向下，子节点按绘制逆序（后画者优先），叠加裁剪矩形。
- 分发：构造 root → target 路径，先捕获（capture）再冒泡（bubble）。
- 返回值：`EventResponse { consumed, request_layout, request_paint }`。
- 焦点：`FocusId` 单焦点链，支持 Tab / Shift+Tab 顺序、方向键导航预留。
- 文本输入：`UiEvent::Ime(ImeEvent)`，组合串由 `TextInput` 控件持有，候选窗交给平台层。
- 指针捕获：按下时记录 target，移动/抬起始终发给该 target（拖拽、滑块依赖此语义）。

## 7. 绘制与渲染

`DrawList` 命令：

- `PushClip(Rect)` / `PopClip`
- `Rect { rect, color, radius, border_width, border_color }`
- `Image { rect, uv, texture, tint, radius }`
- `GlyphRun { rect, uv, atlas, color }`（文字由 text 层切分为字形 quad）

渲染管线：

- 单 pipeline，顶点 32 字节：`pos, uv, color, local, rect_size, radius, border`。
- 圆角与边框用 SDF，在 fragment 内计算覆盖率，避免几何细分。
- 混合：非预乘 alpha，`SrcAlpha / OneMinusSrcAlpha`。
- 裁剪：按 `PushClip` 切批次，使用 `set_scissor_rect`。
- 批处理：连续命令若纹理与裁剪相同则合并；图集与用户纹理分开绑定。
- 颜色空间：`Color` 内部存线性值，着色器输出线性，sRGB target 自动编码。

## 8. 文本

- `cosmic-text` 负责字体发现、shaping、断行、双向文本。
- `swash` 光栅化字形到动态图集（RGBA8，shelf 分配，1024×1024 起步）。
- 缓存键：`(font_id, font_size, 文本内容, 宽度约束)`；布局结果跨帧复用。
- 中文回退链：界面字体 → 系统 CJK 字体。
- 字形 quad 以图集 UV + 颜色写入 `DrawList`，与图片共用管线。

## 9. DPI 与平台

- 框架内部一律使用逻辑点。
- 根节点尺寸 = 物理像素 / `scale_factor`。
- 输入坐标 = 物理像素 / `scale_factor`。
- `WindowEvent::ScaleFactorChanged` → 重设根尺寸并标记全量布局。
- IME：`set_ime_allowed(true)`，`WindowEvent::Ime` 直接映射为 `UiEvent::Ime`。

## 10. 里程碑

| 阶段 | 内容 | 验收 |
|---|---|---|
| M0 | workspace、core 几何/布局/树、wgpu 矩形渲染、winit 窗口 | 窗口内出现正确布局的色块，60fps |
| M1 | 文本、主题、基础控件（Text/Button/Checkbox/Slider/Panel） | 一个可交互的设置页 |
| M2 | 焦点、Tab 导航、IME、滚动、列表虚拟化 | 中文输入与键盘导航可用 |
| M3 | 圆角/边框/阴影/九宫格/动画曲线 | 视觉接近商业游戏 UI |
| M4 | 接入 engine：共享设备或独立 Surface、与 3D 视口合成 | 引擎内 HUD 与编辑器面板可用 |

## 11. 工程门禁

- `cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test` 全绿。
- core 的布局算法必须有单元测试（约束传播、flex、裁剪、命中）。
- demo 作为视觉回归基准，每次改动截图对比。
- 不引入 unsafe，除非有注释说明与测试覆盖。