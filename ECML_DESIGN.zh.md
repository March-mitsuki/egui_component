# ECML 贡献者指南

[English](ECML_DESIGN.md) | [中文](ECML_DESIGN.zh.md)

本文定义可选 `ecml` feature 的设计目标、架构边界与行为约定。修改语言、绑定 API、渲染或热更新流程之前，请先阅读本文。应用集成见 [ECML 用户指南](examples/ecml_hello_world/README.md)，已支持语法见 Gallery 的 ECML 页面（`examples/gallery/content/zh/ecml/`），仓库通用协作流程见[贡献指南](CONTRIBUTING.zh.md)。

## 目标与边界

ECML（egui_component Markup Language）让开发者在应用运行期间修改受支持的 UI 结构、文字和样式，无需重新编译 Rust，也不丢失应用状态。模板描述界面，Rust 持有状态并实现业务行为。修改 Rust handler、注册项、组件实现或语言能力仍需编译。

运行时必须保持宿主无关：接收 `egui::Ui` 与本库 `Theme`，复用现有组件，将窗口、输入、渲染及重绘调度交给宿主。不得把 eframe、winit 或某个渲染器引入 ECML 运行时依赖。eframe 只是示例启动器。bevy_egui 等宿主需要兼容的 egui 版本并处理重绘请求；目前回调没有 Send/Sync 约束，集成时应考虑主线程存储。当前尚未提供可运行的 Bevy 集成示例。

ECML 必须保持可选；未来新增的解析器或监听依赖应通过 feature 隔离，并按需限制平台。纯 Rust 组件用户不应被要求采用 ECML 或额外的公开布局 API。

ECML 是 Vue 风格的自定义标记语言，不承诺 XML/HTML/Vue 兼容，不实现 CSS 布局、Rust 代码生成、反射或脚本环境。不得通过字符串暴露任意字段或 Rust 函数。

## 模块职责

| 文件 | 职责 |
| --- | --- |
| `src/ecml/mod.rs` | 只声明模块和重新导出，不放实现 |
| `src/ecml/runtime/mod.rs` | `Error`、`Builder::load` 和 View 生命周期（每个 pass 的 show、执行 handler、错误窗口） |
| `src/ecml/runtime/value.rs` | 公开的值类型：`Value`、`ValueKind`、`BindingValue` |
| `src/ecml/runtime/builder.rs` | 注册项（binding、handler、validator、列表）及 `Builder`、`RowBuilder` |
| `src/ecml/runtime/bind.rs` | `Bind` 和 `Row`，由 `#[derive(ecml::Bind)]` 和 `#[ecml::bind]`（`style_macros/src/bind.rs`）实现 |
| `src/ecml/runtime/late.rs` | 用路径指明列表行的注册项，加载时并入各自的列表 |
| `src/ecml/runtime/eval.rs` | 一个 pass 的解释器状态：读取 binding 和属性表达式、循环内缓冲 model 写回、handler 排队 |
| `src/ecml/runtime/render.rs` | 遍历节点树：分支、片段、循环和布局容器 |
| `src/ecml/runtime/controls.rs` | 内置控件，每个标签一个函数 |
| `src/ecml/runtime/form.rs` | `<form>`、带 `validate` 的 field，以及 `$submit`/`$reset` |
| `src/ecml/runtime/modal.rs` | dialog 和 drawer |
| `src/ecml/runtime/rust_widget.rs` | `x-` 标签和 `Cx` 的后端 |
| `src/ecml/parser.rs` | 标记与序言（import、define）解析、源码偏移、语法与输入限制，不访问应用状态 |
| `src/ecml/template/mod.rs` | 只声明子模块和共用的 import |
| `src/ecml/template/node.rs` | 编译产物：运行时绘制的节点、节点种类，以及属性里的表达式 |
| `src/ecml/template/literal.rs` | 字面量：数值、主题颜色与色阶，以及组成表达式的 `Leaf` |
| `src/ecml/template/registry.rs` | Rust 注册的名字，以及把解析结果编译成节点树的 `Registry::compile` |
| `src/ecml/template/compiler.rs` | 编译器状态：frame（根文件或一个组件实例）、循环作用域和 id |
| `src/ecml/template/names.rs` | 名字解析：binding、prop、行的值、handler（含 `$close`、`$submit`、`$reset`）和列表 |
| `src/ecml/template/attrs.rs` | 属性值：长度、数值、条件、`:` 表达式、文字和样式字段 |
| `src/ecml/template/tree.rs` | 元素与指令：`e-for`、`e-if` 链、子元素，以及所有元素共用的检查 |
| `src/ecml/template/tags.rs` | 内置标签，每个标签一个分支 |
| `src/ecml/template/containers.rs` | 有专门子元素规则的标签：dialog、drawer、form、field 和 choice |
| `src/ecml/template/components.rs` | 引入的组件、props 与 slot，以及 Rust 控件（`x-` 标签） |
| `src/ecml/source.rs` | 来源、把 import（应用自己的文件和各个包的文件）解析成文件集合，以及原生后台轮询每一个文件 |
| `src/ecml/package.rs` | `Package`，以及展开已注册的包和它们的依赖 |
| `src/ecml/markdown.rs` | 开启 `markdown` 时：读取 `.md` 根文件（front matter 中的 import、ECML 元素、预览、`file=` 代码块），以及 `markdown_element` 映射的元素和它们的 prop |
| `src/ecml/template/markdown.rs` | 开启 `markdown` 时：编译 `.md` 根文件中的 ECML 和映射组件的实例 |
| `src/ecml/runtime/markdown.rs` | 开启 `markdown` 时：绘制文档，并在原位绘制其中的 ECML |
| `style_macros/src/ecml.rs` | `ecml::source!`、`ecml::sources!` 和 `ecml::package!`：编译期找到文件，在 release 和 WASM 构建中嵌入 |
| `src/ecml/tests.rs` | 语法、绑定、布局、交互、身份及热更新回归测试；derive 的测试在 `tests/bind.rs` |

流程为：来源 → 解析文件（根文件及其引入的全部文件）→ 展开组件并做 schema/绑定校验 → 可渲染节点 → 现有组件调用。仅在加载或替换模板时解析，不逐帧解析。校验时将 binding 和 handler 名称解析为索引，绘制时直接使用。重组内部文件时应保留公开的 `egui_component::ecml::*` 路径。

## 语言与命名约定

- 组件标签必须与公开组件模块名一致，例如 `text_edit`，不添加 `input` 等别名。模块存在不代表自动支持 ECML，必须有显式适配。
- `layout`、`template` 和 `slot` 是内置保留结构：`layout` 直接映射 egui，`template` 只分组、不创建布局，`slot` 标出组件绘制调用方内容的位置。不得仅为标记语言添加公开 Row/Column 组件，也不接受 `row`/`column` 别名。
- 适配器把样式属性（`size`、`variant`、`color` 等）映射到组件用 `XStyle::builder()` 构造的 `XStyle`，其余属性（`hint_text`、`aria_label`、`loading`）映射到 builder 方法；`disabled` 用 `ui.add_enabled` 添加组件。遵循 [CONTRIBUTING.zh.md](CONTRIBUTING.zh.md#组件-api-约定) 中的组件 API 约定。
- 保留 egui 字段名和 snake_case。结构化属性使用 `item_spacing.x` 这样的点号路径，不使用 `gap_x`、`item_spacing_x`。Rust 里是数组的字段和 Rust 一样写下标，例如 `shadow.offset[1]`。
- 组件样式结构体的字段以 Rust 字段路径作为属性名，例如 `palette.hover_fill`、`popup_frame.stroke.width`（见“Style 字段”）。嵌套的 `TextStyle` 是例外：field 和 checkbox 上的 `label_style.size`、`:label_style.color` 接受 `<text>` 的属性，取值相同；它们的 `variant` 和 `size` 和 `TextStyle::builder()` 的选项一样，先选好样式，再由 `font.*` 覆盖。写了的字段覆盖组件的 builder 为标签构造出的样式，没写的保持不变。
- 解析器保留完整属性名；schema 显式定义每个支持路径的类型、默认值及映射。UI 点号属性不等于嵌套状态绑定或任意 Rust 反射。
- 指令使用 `e-`，动态属性使用 `:`，事件使用 `@`。当前表达式仅包含已注册名称、文本插值、条件（`true`、`false`、`!`、`&&`、`||`、比较、`$contains_pointer.<id>`、`$contains_focus.<id>`）、`name.unwrap_or(value)`，以及样式属性中的 `cond ? value : value`（见“动态样式”）。简单的判断写在模板里，计算放在 Rust getter 中。
- 表达式的语义和名字跟随 Rust，拼写跟随标记语言。跟随 Rust：类型严格、不做隐式转换、没有真假值（truthiness）、唯一的方法是 Rust 的 `unwrap_or`、`==` 比 `&&` 和 `||` 优先。跟随标记语言：关键字小写（`true`、`false`、`none`），文本用单引号，用 `cond ? a : b` 选择值。需要 `Option` 的地方给出一个值时，它被当作 `Some(值)`，所以模板里从不写 `Some(...)`。新语法同样遵守这两条。
- 未知标签/属性、重复项、非法值、未注册名称和类型/读写能力不匹配必须报错，不得静默忽略未支持语法或进行有损转换。

自定义语法要求一个根节点，属性值必须带引号；不带值的只有 `e-else`、`e-pre`、`#name` 和 bool 简写（见下文）。根节点之前只能写注释、`import` 行和 `define` 块（见“组件”）。支持自闭合节点、文本、注释，以及五种具名实体（`amp`、`lt`、`gt`、`quot`、`apos`）。与 HTML 相同，不构成 `&名称;` 的 `&` 按字面处理，所以条件里的 `a && b` 不需要转义。`<markdown>` 的内容和 HTML 的 `<script>` 一样是原始文本：一直读到 `</markdown>`，不含元素，也不解码实体。名称段使用 ASCII 字母或下划线开头，后续允许字母、数字、下划线和连字符；属性路径可用点号连接名称段，并可带 `:`/`@`/`#` 前缀；属性名的段后面可以跟 `[数字]`，例如 `shadow.offset[1]`，它是属性名的一部分，不是表达式，所以方括号里不能写名字或空格；标签名只有 Rust 控件的 `x-alias.name` 可以带点号。`true`、`false` 和 `none` 是保留的字面量：已注册的 binding、handler、list、控件以及 `e-for` 的别名都不能使用这些名字。每个文件上限 256 KiB、最多 64 层节点；一个文件及其引入的全部文件（包括包里的文件）最多 256 个。错误包含文件、行、列；文本插值错误目前定位到所属节点。

### bool 简写

```html
<button disabled>Save</button>
<scroll_area framed max_height="240.0">...</scroll_area>
```

- 与 HTML 和 Vue 相同，只写名字、不写值的 bool 属性等于 `name="true"`；不写就是该属性的默认值。默认为 true 的属性（如 `auto_shrink`）仍需写 `="false"` 关闭，`name="true"` 和 `name="false"` 照常可用。
- 只有 bool 目标接受简写：内置 bool 属性，以及组件和 Rust 控件中声明为 `bool` 或 `Option<bool>` 的 prop（对 `Option<bool>` 来说简写即 `Some(true)`）。其他属性省略值会在加载时报错。`:name`、`@event`、`e-model`、`e-for`、`e-if`、`e-else-if` 和 `id` 不能省略值；`e-else` 和 `#name` 不变。
- 解析器记录属性是否写了值，所以简写与 `name=""` 不同：空字符串对文字属性仍是合法值。

## 布局约定

布局设置直接映射 egui，不另造布局引擎。新增属性时必须同时明确子节点排列和空间分配行为。

属性名沿用 egui 的字段名或 builder 名：`egui::Layout` 的字段，以及去掉 `set_` 前缀的 `Ui` setter（`max_width` 的效果就是 `Ui::set_max_width`），与 egui 自己的 builder（如 `ScrollArea::max_height`）的命名方式一致。

| 设置 | 当前行为 |
| --- | --- |
| `main_dir` | `Layout::main_dir`：默认 `top_down`，另支持 `bottom_up`、`left_to_right` 和 `right_to_left` |
| `main_wrap` | `Layout::main_wrap`，bool：下一个子元素放不下时另起一行（或一列） |
| `main_align` | `Layout::main_align`：默认 `min`，可选 `center`、`max`。与 egui 相同，它只在 justify 后的槽位内移动子元素，所以要配合 `main_justify` 使用；它不能让一组元素居中 |
| `main_justify` | `Layout::main_justify`，bool：每个子元素的槽位占满主轴 |
| `cross_align` | `Layout::cross_align`：默认 `min`，可选 `center`、`max` |
| `cross_justify` | `Layout::cross_justify`，bool：每个子元素的槽位占满交叉轴 |
| `width`、`height` | `Ui::set_width`/`set_height`：同时设置最小值和最大值 |
| `min_width`、`min_height` | `Ui::set_min_width`/`set_min_height`：把布局撑到至少这么大，不会缩小 |
| `max_width`、`max_height` | `Ui::set_max_width`/`set_max_height`：区域上限为 `min(max, 可用尺寸)`，较窄的区域由父布局的 `cross_align` 决定位置（在父布局上写 `cross_align="center"` 即可居中）。与 egui 相同，比上限更宽的内容仍会溢出 |
| `take_available_width`、`take_available_height` | `Ui::take_available_width`/`take_available_height`，bool：占满该轴的剩余空间 |
| `item_spacing.x`、`item_spacing.y` | `Spacing::item_spacing`；未指定的轴分别继承父 Ui |
| `disabled` | `Ui::disable`，bool：所有子元素都被禁用，不论它们自己的 `disabled` 是什么 |
| `opacity` | `Ui::multiply_opacity`，`f32`，0.0 到 1.0；嵌套的布局相乘 |
| 作用域 | 所有设置只影响当前布局及后代，不影响兄弟布局或外部 Rust Ui |
| 横向空间分配 | 初始高度为 `ui.spacing().interact_size.y`（或 `height`/`max_height`），随内容增长，与 `Ui::horizontal` 一致 |
| 纵向空间分配 | 使用可用宽度，向父级报告实际占用区域，不隐式拉伸全部子节点 |

尺寸、间距和 `opacity` 是 `f32`（见“数值”），bool 属性接受 `true`、`false` 或 `:` 条件；`main_dir`、`main_align` 和 `cross_align` 只接受常量。尺寸按 egui 的顺序应用：先 `width`/`height`，再最小值，再最大值，最后 `take_available_*`。

方向变化不改变物理 x/y 轴含义。`right_to_left` 的横向布局会占满剩余宽度，并把第一个子元素画在最右侧，所以在 `left_to_right` 行的末尾嵌套一个它，就能像 egui 一样把子元素推到行尾。绘制顺序也是 Tab 顺序，因此 `right_to_left` 组内是从右往左依次 Tab。`bottom_up` 与 egui 相同，会占满剩余高度。布局不额外增加滚动、裁剪或内容缩小，沿用 egui 溢出和父级裁剪行为。未指定宽度的 text_edit 仍使用可用宽度。不要误将全部剩余高度分给横向布局，否则可能把后续控件推到窗口外。

wrap 比 egui 的 `main_wrap` 多一步：为了保持 ID 稳定，每个元素都画在自己的 scope 子 Ui 里，而 egui 只有在控件向 placer 申请尺寸时才会换行，scope 不会这样做。所以在 `main_wrap` 布局里，运行时会记住每个子元素上一个 pass 的尺寸，像 egui 的 placer 一样，在放不下当前非空行剩余空间的子元素之前调用 `Ui::end_row`；尺寸新出现或变化时会重画这个 pass（`request_discard`），所以第一帧就能正确换行。`e-for` 在这里算一个子元素，它的各行在它内部换行。

justify 决定的是子元素的槽位。与 egui 自己的控件一样，button 会填满槽位，所以 `cross_justify` 能得到整行宽的按钮；text、switch 和 checkbox 保持自己的尺寸，在槽位内按布局的对齐方式放置，所以 `main_justify` 配合 `main_align="center"` 能让单个 text 居中。滚动区域、网格和面板需要独立约定，不应隐式塞进 `layout`。

## Frame 约定

`layout` 和 `frame` 是内置容器。每个容器对应一个 egui 子 Ui，标签上的属性只作用于这个 Ui 或 frame：`layout` 接受 `Layout` 的字段以及间距、尺寸等 Ui 设置，`frame` 只接受 `egui::Frame` 的字段。两者都不接受对方的属性；两样都需要时就嵌套，与 Rust 里写 `Frame::show(ui, |ui| ui.with_layout(...))` 一样。

`<frame>` 用给定字段绘制 `egui::Frame::new()`，包住子元素。与 egui 相同，它的内容 Ui 沿用父级布局，所以放在 `left_to_right` 行里的 frame 会从左到右排列子元素；要改变方向，在里面嵌套 `layout`。各字段的默认值与 `Frame::new()` 相同：没有边距、填充、描边和圆角。

| 属性 | egui 字段 |
| --- | --- |
| `inner_margin`、`inner_margin.left`/`.right`/`.top`/`.bottom` | `inner_margin: Margin`。不带后缀的属性设置四边，带边名的属性覆盖对应一边；取值为 -128 到 127 的整数，因为 `Margin` 使用 `i8` |
| `outer_margin`、`outer_margin.<边>` | `outer_margin: Margin`，规则相同 |
| `fill`、`:fill` | `fill: Color32`，取自 `$theme.colors…` 路径 |
| `stroke.width`、`stroke.color`、`:stroke.color` | `stroke: Stroke`。宽度为有限非负的 `f32`，egui 把它计入 frame 的总边距，位于外边距和内边距之间 |
| `corner_radius`、`corner_radius.nw`/`.ne`/`.sw`/`.se` | `corner_radius: CornerRadius`；取值为 0 到 255 的整数，因为它使用 `u8` |
| `shadow`、`:shadow` | `shadow: Shadow` 整体：主题里的一套阴影 `$theme.shadow.popover` 或 `$theme.shadow.dialog`，或者 `none`，即 `Shadow::NONE` |
| `shadow.offset[0]`、`shadow.offset[1]` | `offset: [i8; 2]`，向右和向下为正；取值为 -128 到 127 的整数 |
| `shadow.blur`、`shadow.spread` | 取值为 0 到 255 的整数，因为它们使用 `u8` |
| `shadow.color`、`:shadow.color` | `color: Color32`，取自 `$theme.colors…` 路径 |

单个 `shadow.*` 覆盖整套的 `shadow`，与书写顺序无关。`Frame::new()` 没有阴影，阴影颜色是透明的，所以在 `<frame>` 上只写 `shadow.blur` 什么也画不出来：先用 `shadow` 选一套，或者写上 `shadow.color`。每个字段都可以写 `:` 表达式，所以边距和圆角可以来自与其 egui 类型相同的 binding（见“数值”）。

带 `id` 的 `layout`、`frame` 和 `card` 会把 egui response 交给 `View::response(id)`：layout 是它分配到的区域，frame 和 card 是整个 frame（含外边距），与 `Frame::show` 返回的一致。

`card` 和 `separator` 是带布局效果的组件：

- `<card size="sm|md|lg">`（默认 `md`，也支持 `:size`）用 Rust `card` 组件的主题边框（内边距、圆角、背景和描边；可用 `frame.*` 覆盖，见“Style 字段”）包住子元素，并从上到下排列；需要其他方向或间距时，在里面嵌套 `layout`。与块级元素类似，卡片在纵向父布局中占满可用宽度，在横向行里则贴合内容。
- `<separator ratio="0.5" />` 使用 Rust `separator` 组件，沿父布局的主轴画一条线，长度为可用长度的 `ratio`（0.0 到 1.0，默认 1.0）。它不接受子元素。

## 状态、交互与身份

状态属于调用方。View 保存访问器和 handler，不持有字段的长期可变引用，也不维护整个应用状态的 JSON 副本。`.model()` 注册返回值的 getter 与接收拥有值的 setter；getter 可以 clone 一个字段，也可以返回计算值（如"全部完成"，其 setter 作用于每一行）。`Value` 拥有自己的数据，所以读取最多一次 clone，与改为返回值之前相同；`.bind()` 注册只读 getter；`.on()` 显式注册 handler。类型校验不得依赖执行 getter。

当前值类型为 String、bool、i8、u8、i32、i64、u64、f32 和图标（`egui::ImageSource<'static>`，例如 `icon::lucide::HEART`，见“图标”）。各类型保持自己的 Rust 类型，彼此之间不做转换（见“数值”）；可编辑控件分别要求 text_edit 的 String、slider 的 f32，以及 switch 和 checkbox 的 bool。getter 按需执行，没有依赖追踪和缓存，不应产生业务副作用。setter 只应同步更新状态；外部副作用放在显式 handler 中，handler 不应执行阻塞绘制的长任务。

主题不是状态：宿主和其他组件一样用 `egui_component::set_theme` 设置一次，`View::show` 按 `Ui` 当前的亮色或暗色（跟随 egui 的 visuals）绘制。`$theme` 路径读取的就是这个主题，所以切换明暗主题不需要重新编译。模板不能替换主题。要让界面切换主题，就注册一个 bool（开关用 `.model("dark", ...)`，按钮用一个翻转它的 handler），由宿主根据这个 bool 调用 `ctx.set_theme`，传入 egui 的 `Theme::Light` 或 `Theme::Dark`。两个示例都是这样做的。不计划提供 runtime 辅助：这只是一行应用代码，而且 egui context 本来就归宿主所有。

一个 View 表示一个 Context/viewport 中的一个挂载实例，每 pass 调用一次。多个挂载位置使用独立 View。必须保留以下更新约定：

1. 新帧首次 show 时采用有效的待替换模板。
2. 绘制组件，立即写回 model 编辑。
3. 收集点击，遍历结束后按组件树顺序执行 handler；handler 能读到本次遍历的 model 更新。
4. 编辑或 handler 执行后请求重绘。后续 pass 展示更新后的状态，不重复提交 model 写回或 handler；这些 pass 中 text_edit 使用只读模式，避免编辑重放。

这是每帧最多一次提交，不是对 egui discarded pass 的事务回滚。同一帧的不同 pass 之间不能替换模板树。

显式 ID 必须非空且在 View 内唯一。身份由实例命名空间、viewport、显式 ID（或自动结构路径）和标签共同组成。兼容的显式标识控件移动后保留焦点/编辑状态；改变标签会改变身份。自动 ID 不保证结构修改后稳定。删除再插入节点不保证清空 egui 内存。未来的数值编辑器需要把 `-`、`1.` 等中间文本与业务值分开保存。应用级表单草稿、保存和取消仍由 Rust 管理。

## 来源、热更新与诊断

`ecml::source!("path")` 相对调用方的 `CARGO_MANIFEST_DIR` 定位，并在调用方编译上下文选择分支：

| 调用方配置 | 来源 |
| --- | --- |
| 原生平台，开启 debug assertions | 文件与热更新 |
| 原生平台，关闭 debug assertions | 编译期用 `include_str!` 嵌入根文件和每一个被引入的文件 |
| WASM，无论是否开启 debug assertions | 编译期嵌入，同上 |

`source!` 是 `style_macros` 中的 proc macro。它在编译期读取每个文件的序言，按和运行时相同的字面规则跟随 import，为每个文件生成一次 `Source::with_import`，得到一个 inline source；每个文件都是一个 `include_str!`，因此修改任何一个都会重新编译。它只扫描 import 行，除此之外不重复任何语法；读不到或扫描失败的文件只会在嵌入分支里变成 `compile_error!`，原生 debug 构建则在加载时通过常规的错误路径报告同样的问题。宏负责资源打包，不负责语义校验；`.load()` 仍在运行时解析和校验。首次失败返回 `Error`，目前没有启动错误占位视图。

`ecml::package!("dir")` 为包做同样的事（见“包”）：它在包所在的 crate 里展开，所以 `dir` 相对包 crate 自己的 `CARGO_MANIFEST_DIR` 定位，包名取 `env!("CARGO_CRATE_NAME")`。原生 debug 构建得到 `Package::dir`，从目录读取，和应用自己的文件一样热更新，即使目录在 Cargo 的 registry 里；release 和 WASM 构建得到 `Package::inline`，嵌入 `dir` 下所有 `.ecml` 文件。`source!` 会跳过 `package/path` 形式的 import，每个包自己嵌入自己的文件。

开启 `markdown` feature 时，`source!` 也接受 `.md` 文件：它跟随 front matter 中的 `import` 行，并嵌入 `file=` 代码块引用的文件（这些文件不再扫描）。

`ecml::sources!("dir")` 相当于对 `dir` 下每个 `.ecml` 和 `.md` 文件使用 `source!`，用于按路径加载大量文件的应用，例如文档站点的页面。原生 debug 构建得到一个指向该文件夹的 `Sources`：文件存在时 `get(path)` 返回 `Source::file`，所以新增文件不需要重新编译。release 和 WASM 构建按 `source!` 的方式找出每个文件需要的文件，每个只嵌入一次，并附上一张表记录每个文件需要哪些文件；`get` 只用这些文件构建 `Source::inline`。`paths()` 列出所有 `.ecml` 和 `.md` 文件，路径相对于 `dir`。

`Source::inline`（加上为它引入的文件调用的 `with_import`）与原生 `Source::file` 可显式覆盖。inline 的名字是规范化后的路径，import 按它解析，和文件一样。

原生后台线程每 150ms 重新读取上次加载的每一个文件；只要有一个变了，就从根文件重新读取整张 import 图，因此新引入的文件也会被监视。它只保留最新候选，绝不访问 State 或 handler。首次 show 提供用于唤醒的 Context/viewport。UI 线程在下一帧边界校验候选，仅成功时替换模板树。无效修改或读取失败保留旧树，并通过错误窗口和 `last_error()` 暴露诊断；有效替换会清除错误。状态和注册 handler 保留。View drop 时停止并回收线程。`View::replace(text)` 同样暂存根文件的替换，并重新读取它引入的文件，但该显式调用的解析是同步的。

将轮询替换为系统监听时，也必须保留有界工作、空闲唤醒、原子保存恢复和最新候选行为。文件与嵌入来源共用校验和渲染路径。浏览器热更新需要宿主传输机制，不能依赖原生文件轮询。

## 循环（e-for）

本节定义 `e-for` 的约定。语法说明和可编辑 demo 见 Gallery 的 ECML 页面；修改下述行为前先更新本文。

### 模板语法

```html
<layout e-for="todo in todos" id="todo_row" main_dir="left_to_right" item_spacing.x="8.0">
    <checkbox e-model="todo.done" />
    <text>{{ todo.title }}</text>
    <button variant="ghost" @click="todo.remove">Delete</button>
</layout>
```

- `e-for="<别名> in <列表名>"` 重复所在元素自身，可用于除根节点外的任意元素。别名与列表名遵循名称段规则。
- key 不在模板中声明，由 Rust 注册列表时提供，避免扩展表达式语言，也避免把位置当作 key。
- `别名.名称` 只解析为该列表显式注册的行绑定或行 handler，不是字段反射或嵌套状态路径。未加前缀的名称仍解析为根注册项。
- 行事件写作 `@click="todo.remove"`，不支持 `remove(todo)` 等调用语法；handler 所属行由别名决定。
- 不暴露 index。序号等派生值放在 Rust 行 getter 中计算。

### Rust 注册

```rust
.list(
    "todos",
    |s| Box::new(s.todos.iter().filter(|t| s.filter.matches(t))), // 读：Rust 负责过滤与排序
    |s, id| s.todos.iter_mut().find(|t| t.id == *id),             // 写：按 key 定位
    |t| t.id,                                                     // key：Clone + Eq + Hash + Debug + 'static
    |row| row
        .model("done", |t| t.done, |t, v| t.done = v)
        .bind("title", |_s, t| t.title.clone())
        .bind("selected", |s, t| s.selected == Some(t.id))
        .on("remove", |s, id| s.todos.retain(|t| t.id != *id)),
)
```

- 读取访问器返回借用 `&S` 的迭代器（`Box<dyn Iterator<Item = &T>>`），可在 Rust 中过滤、排序，不要求底层是 Vec。读取必须保持返回迭代器。key 需要实现 `Debug`，以便报告重复 key。
- 写回与 handler 只通过 key 定位行：model 写回调用查找访问器（`for<'a> Fn(&'a mut S, &K) -> Option<&'a mut T>`），返回 `None` 时丢弃该写回并请求重绘；行 handler 为 `FnMut(&mut S, &K)`。不得使用位置定位，因为先执行的 handler 可能已增删行。
- 行 `bind` getter 接收 `(&S, &T)`，用于依赖全局状态的派生值；行 `model` getter 返回 `&T` 内借用值，setter 只接收 `&mut T` 并同步写回。
- 行注册项名称在该列表内唯一；列表名与根绑定、handler 共用命名空间，不得重名。

### 运行时语义

- 遍历期间迭代器借用 `&S`。循环体内的所有 model 写回（行 model 与根 model）先缓冲，在该循环遍历结束后按树顺序提交：行写回经查找访问器，根写回经根 setter。
- 因此同一 pass 中，写回之后、同一循环内的节点仍读到旧值。写回会请求重绘，下一 pass 显示新值；这是已接受的取舍，用于避免可变借用冲突和逐行重新查找。
- 点击仍在整棵树遍历结束后按组件树顺序执行，行事件携带克隆的 key。原有"每帧最多一次提交"和后续 pass 只读的约定不变。
- 重复 key 无法在编译期发现。运行时只渲染首个出现的行，跳过其后重复行，并通过错误窗口和 `last_error()` 报告列表名与重复 key，不得静默。该运行时错误每个 pass 重新计算，key 恢复唯一后自动清除；`last_error()` 优先返回模板错误。内部以 `dyn Any` 擦除行类型，缓冲写回和行事件中的 key 克隆进 `Rc`。
- 放在 `<virtual_list>` 里的循环只绘制视口附近的行，见“Virtual list”。

### 身份

- 行身份 = 循环节点身份（显式 `id` 或自动结构路径）+ 行 key 的哈希；行内节点在其下继续使用显式 ID 或行模板内结构路径。
- 因此增删、排序、中间插入行不会影响其他行的焦点和编辑状态。
- 建议在 `e-for` 元素上设置显式 `id`；否则热更新调整外层结构会改变循环身份，行内焦点随之丢失。
- 显式 ID 仍在整个 View 内唯一，行模板中的 ID 只计一次，运行时与行 key 组合。v1 中 `View::response(id)` 不返回循环内节点；如需要，以后另加按列表与 key 查询的 API。

### 编译期错误（v1）

以下情况必须报错并给出位置：未注册的列表；`e-for` 值格式错误；别名与根注册项或外层别名重名；在循环外使用别名；`别名.名称` 或 `别名.列表` 未注册；对只读行绑定使用 `e-model`；值类型不匹配；根节点使用 `e-for`；行注册项重名；列表名与同一层的绑定或 handler 重名；`e-for` 与条件指令位于同一元素（见下文）。

### 嵌套循环

嵌套沿用同样的显式注册，不使用反射：行 builder 注册子列表，`e-for="item in group.items"` 中的 `group.items` 解析到该注册项，与 `group.name` 解析到行绑定的方式相同。

```html
<layout e-for="group in groups" id="group">
    <text variant="heading">{{ group.name }}</text>
    <layout e-for="item in group.items" id="item" main_dir="left_to_right">
        <text>{{ item.label }}</text>
        <button @click="item.remove">Delete</button>
    </layout>
</layout>
```

```rust
.list("groups", |s| Box::new(s.groups.iter()),
      |s, name| s.groups.iter_mut().find(|g| g.name == *name), |g| g.name.clone(),
      |group| group
          .bind("name", |_, g| g.name.clone())
          .list("items",
                |_s, g| Box::new(g.items.iter()),          // 读：(&S, &父行)
                |g, id| g.items.iter_mut().find(|i| i.id == *id), // 查找：在 &mut 父行内
                |i| i.id,
                |item| item
                    .bind("label", |_, i| i.label.clone())
                    .on("remove", |s, (group, id)| { /* key 路径 */ })))
```

- 子列表的读取访问器接收 `(&S, &T)`，`T` 为父行；查找访问器接收 `&mut T` 和子 key，因此写回从根开始逐层定位。子列表行的 key 类型是 key 路径 `(父路径, 子 key)`：两层时行 handler 接收 `(&mut S, &(K1, K2))`，三层时为 `&((K1, K2), K3)`。key 函数仍只返回子行自己的 key。
- 模板必须写明注册名：`{{ item.label }}`，而不是 `{{ item }}`。
- `别名.列表` 可以引用作用域内任意别名，不限于最内层。内层循环仍可访问外层别名（如在 item 循环内使用 `group.name`）；内层别名不得与外层别名重名。
- 最外层循环内任意位置的写回都缓冲到该循环结束。重复 key 只在同一父行的子行之间检查，同一子 key 可出现在不同父行下。行身份逐层叠加：循环身份 + 外层 key 哈希 + 内层循环身份 + 内层 key 哈希。

## 派生注册

`#[derive(ecml::Bind)]` 加上类型 `impl` 块上的 `#[ecml::bind]`，让模板能用的东西就写在类型旁边。`View::<State>::derived()` 返回一个已经全部注册好的 `Builder`。

derive 是 builder 之上的一层：builder 能注册的，标注都能写；builder 不为 derive 增加任何东西。标注表达不了的，仍可在它返回的 builder 上手写。

```rust
#[derive(Default, ecml::Bind)]
#[bind(trash = lucide::TRASH)] // 常量，例如图标
struct State {
    #[model]
    draft: String,
    #[list(filter = Self::shows)]
    todos: Vec<Todo>,
    next_id: u64, // 没有标注，模板看不到
}

#[ecml::bind]
impl State {
    #[bind]
    fn can_add(&self) -> bool { !self.draft.trim().is_empty() }
    #[model(set = Self::set_all_done)]
    fn all_done(&self) -> bool { self.todos.iter().all(|t| t.done) }
    #[on]
    fn add(&mut self) { /* ... */ }
    #[on("todos.remove")] // 模板里的 todo.remove
    fn remove(&mut self, id: &u64) { self.todos.retain(|t| t.id != *id) }

    fn shows(&self, todo: &Todo) -> bool { /* ... */ }
    fn set_all_done(&mut self, done: bool) { /* ... */ }
}

#[derive(ecml::Bind)]
struct Todo {
    #[key]
    id: u64,
    #[model]
    done: bool,
    editing: Option<String>,
}

#[ecml::bind]
impl Todo {
    #[bind]
    fn editing(&self) -> bool { self.editing.is_some() }
    #[on]
    fn cancel(&mut self) { self.editing = None }
}

ecml::View::<State>::derived()
    .load(ecml::source!("todos.ecml"))?;
```

- 只注册标注过的内容，所以模板仍然只能访问 Rust 点名的东西。标注与 builder 的方法同名：字段用 `#[model]`、`#[bind]`、`#[list]`；方法用 `#[model(set = f)]`、`#[bind]`、`#[on]`、`#[validator]`、`#[list(find = f)]`、`#[widget]`；struct 本身用 `#[bind(名字 = 常量)]` 和 `#[view(...)]`。一个字段或方法最多一个标注，其中的字符串（`#[model("title")]`）是注册时用的另一个名字。字段的 `#[model]` 上写 `set = f`，会用它代替直接赋值。
- 方法的 `self` 就是 `impl` 所属的类型。在行类型里，`self` 是那一行：`#[on]` 方法只改自己这一行，pass 结束后按 key 找到它，和 model 写回一样。如果那时行已被删除，handler 不会执行。
- 行的方法需要的不止这一行时，写在持有列表的类型上，并用路径指明：`#[on("todos.remove")] fn(&mut self, &Key)`、`#[bind("todos.selected")] fn(&self, &Todo) -> V` 和 `#[validator("todos.title_ok")]`。持有列表的也可以是行类型。状态可以直达更深的行，如 `"projects.tasks.remove"`，handler 收到 key 路径 `&(ProjectKey, TaskKey)`；行类型只能指向自己列表里的行。
- 路径在加载模板时解析，那时所有注册都已完成，所以也能指向手写注册的列表。路径没有对应的列表，或方法接收的行类型、key 类型不同，都会在加载时报错。
- `#[key]` 标注用来识别一行的字段，并实现 `ecml::Row`；不作为列表的行的类型不需要它。标注多个字段时，key 是按字段顺序组成的元组。它本身不是注册项，要让模板读取就再加 `#[bind]`。它不能同时是 `#[model]`，因为改了 key 就成了另一行。
- `#[list]` 字段是 `Vec`，或任何 `iter()` 和 `iter_mut()` 产出行的类型。model 写回时从第一行起逐行比较 key 来定位，也可以用 `find = f` 换一种查找方式。`filter = f`（`f: fn(&Self, &Row) -> bool`）选出要显示的行；在嵌套列表里 `Self` 是父行。行类型不能包含自己的列表。
- 需要排序，或行不在同一个字段里时，把 `#[list(find = f)]` 标在方法 `fn(&self) -> impl Iterator<Item = &Row>` 上，返回任何产出引用的 `IntoIterator` 都行；`f` 是 `fn(&mut self, &Key) -> Option<&mut Row>`。行类型的方法还可以多接收状态：`fn(&self, &State)`，类型必须就是这个 View 的状态，否则加载时报错。
- 行没有自己的标注时（例如数字），由列表用 `key = f`（`f: fn(&Row) -> Key`）给出 key，行的值按路径标注：`#[bind("numbers.even")]`。
- `#[widget]` 标在不带 `self` 的 `fn(ui: &mut Ui, cx: &mut Cx<Self>, ...) -> Response` 上：和所有 Rust 控件一样，它用 `cx.update` 修改状态。`cx` 之后的参数就是 prop，名字和类型只写一次；控件要用 `cx.set` 写入的参数标 `#[model]`；函数里不读取的参数可以用 `_` 开头，它不算在 prop 名里。插槽和 handler 没有值可传，所以列在标注里：`#[widget(slots("default"), handlers(on_pick: fn()))]`。带路径时（`#[widget("todos.avatar")]`）接收 `RowCx<Self, Todo, Key>`。行控件也写在状态类型上，因为行类型不知道自己属于哪个状态。
- `#[view(package = ..., enum_type = ..., error_window = ...)]` 以及其中的 `markdown_options` 和 `markdown_element = (kind, source)`，对应 builder 上作用于整个 View 的方法。
- 只有状态能注册控件和 `#[view]`。写在作为列表行的类型上会在加载时报错，不会被忽略。
- derive 接受字段具名的结构体。一个类型只能有一个 `#[ecml::bind]` 块，其他 `impl` 块不受限制。嵌套结构体里的字段不会注册，请为它写一个方法。
- 方法不能捕获外部变量。handler 需要状态以外的东西（例如 channel）时，把它存进状态，或用 `.on()` 注册。
- 两者如何对上：`#[ecml::bind]` 块会加一个关联函数 `__ecml_bind_block`，由 derive 调用；没有这个块时，这个名字解析到 trait `NoMethods`，什么也不注册。如果块的约束比 struct 多，它同样会被无声跳过，所以带泛型参数的类型没有这条退路：必须有一个块（可以是空的），约束也要写在 struct 上。

## 条件分支（e-if）与 template

```html
<layout main_dir="left_to_right" item_spacing.x="8.0">
    <checkbox e-model="todo.done" />
    <template e-if="todo.editing">
        <text_edit id="edit" e-model="todo.draft" />
        <button @click="todo.save">Save</button>
    </template>
    <text e-else-if="todo.done">{{ todo.title }}（已完成）</text>
    <text e-else>{{ todo.title }}</text>
</layout>
```

- `e-if` 和 `e-else-if` 接收一个条件，规则与 `:disabled` 相同：`cond := all ("||" all)*`，`all := term ("&&" term)*`，其中 term 是 `true`、`false`、已注册的 bool（根名称或 `别名.名称`）、`Option<bool>` 上的 `name.unwrap_or(false)`、`$contains_pointer.<id>` 或 `$contains_focus.<id>`，可用 `!` 取反，或者是一个比较（见“比较与 unwrap_or”）。有了字面量，编辑时可以用 `e-if="false"` 临时关闭一个分支，`:disabled="true"` 也与 `disabled="true"` 等价。`&&` 优先级更高，不支持括号；`!` 只作用于一个 term，不能用在比较前（写 `!=`）。其他计算放在 Rust 的 `bind` getter 中。`e-else` 是语法中唯一不带值的属性。
- `e-else-if` 和 `e-else` 必须紧跟在带 `e-if` 或 `e-else-if` 的兄弟元素之后，中间只允许注释。一条分支链最多渲染第一个为真的分支，`e-else` 结束分支链。
- 条件在每个 pass 绘制到分支链时求值一次。循环外的写回是立即的，后面的条件在同一 pass 就能看到；循环内的写回是缓冲的，条件要到下一 pass 才看到。pass 之间模板结构不变，只有选中的分支会变。
- 隐藏的分支不绘制、不占空间，`View::response(id)` 对其中节点返回 `None`。每个分支都是独立的模板元素，有自己的结构路径，因此切换分支不会改变兄弟节点的自动 ID。隐藏与移除一样不保证清除 egui 记忆，获得焦点的控件被隐藏时会失去焦点。显式 ID 仍在所在文件内唯一，跨分支也不得重复。
- 根节点可以使用 `e-if`（条件为假时什么都不画）；`e-else` 和 `e-else-if` 不能用于根节点，因为根节点没有兄弟元素。
- 一个元素最多带 `e-if`、`e-else-if`、`e-else` 之一。条件指令与 `e-for` 不能位于同一元素，应拆成内外两层；不需要布局时用 template。按行过滤应放在列表的读取访问器中。

`template` 与 `layout` 一样是内置保留结构：它只分组，不创建布局。子元素直接绘制到父级 Ui 中，继承父级方向和间距，因此横向 layout 中的 template 会让子元素留在同一行。它只接受 `id` 以及 `e-if`、`e-else-if`、`e-else`、`e-for` 指令，不接受文本内容。`id` 用于循环中标识 template（行身份 = template 身份 + key）；子元素仍使用各自的显式 ID 或结构路径。template 可以作为根节点，因此一个文件可以向宿主 Ui 绘制多个顶层元素。直接写在组件标签里时，`<template #name>` 改为填充该组件的 slot（见“组件”）。和 HTML 的 `<template>` 不同，它的内容总会被绘制。不提供 `<>` 简写。

以下情况必须报错并给出位置：`e-else`/`e-else-if` 前面没有条件兄弟元素，或用于根节点；`e-else` 带值；条件为空、未注册或不是 bool；同一元素上有多个条件指令；条件指令与 `e-for` 同时使用；template 上有其他属性或文本。

## 比较与 unwrap_or

```html
<frame e-if="kind == 'warning'" ...><slot /></frame>
<text e-if="count >= 10 && name != ''">{{ name }}: {{ count }}</text>
<text e-if="task == none">{{ title.unwrap_or('Untitled') }}</text>
<button :width="width.unwrap_or(96.0)">Open</button>
```

- 比较写作 `a op b`，`op` 是 `==`、`!=`、`<`、`<=`、`>`、`>=` 之一。每一边是一个名字（binding、行 binding 或 prop，包括 `unwrap_or`）或字面量：`'text'`、数字、`true`、`false` 或 `none`；至少一边是名字。和 Rust 一样，`a < b < c` 会报错（用 `&&` 连接），引号中的文本可以包含 `||`、`&&`、`?` 和运算符。
- 两边类型相同，不做转换：`String` 和 `String`，数字和同一种数字类型（字面量取另一边的类型，例如 `i32` 上的 `count == 5`，且必须在范围内），`bool` 和 `bool`。图标不能比较。
- `==` 和 `!=` 接受 `Option`：和 `none` 比；和它类型的值比，这个值被当作 `Some(值)`（`kind` 为 none 时 `kind == 'tip'` 为假）；或者和另一个 `Option` 比。不是 `Option` 的一边和 `none` 比较会报错：它永远不是 none。
- `<`、`<=`、`>`、`>=` 接受数字和 `String`，顺序与 Rust 相同（文本按字节比较；`NaN` 的比较结果为假）。`Option` 会报错，而不是采用 Rust 的"none 最小"：写成 `limit.unwrap_or(0) < 3`。bool 在这里没有顺序。
- `name.unwrap_or(value)` 就是 `Option::unwrap_or`：有值时取值，none 时取 `value`，类型是 `Option` 里的类型。`value` 是该类型的字面量；需要计算的默认值放在 Rust getter 里。它可以用在该类型的值能用的任何地方：插值、`:` 属性、prop、比较，以及 `Option<bool>` 的条件。用在不是 `Option` 的名字上会报错；它是 ECML 唯一的方法，其他调用都会报错。

## 插值转义与 e-pre

```html
<text>Write \{{ name }} to show a name</text>    <!-- Write {{ name }} to show a name -->
<text>C:\\{{ dir }}</text>                       <!-- C:\ 后接 dir -->
<text e-pre>{{ not interpolated }}</text>
```

- 和 Handlebars 一样，紧挨在 `{{` 前的反斜杠用来转义：每两个算一个反斜杠，剩下一个时这个 `{{` 按字面显示。所以 `\{{` 是 `{{`，`\\{{ x }}` 是一个反斜杠后接 `x`。其他位置的反斜杠都是普通文本。所有会插值的地方都是这样：文本内容、文本属性、String prop 常量、`<markdown>` 的内容，以及 `:` 属性里的 `'text'`；后者先去掉引号里的转义，所以要写 `'\\{{'` 才得到 `{{`。
- `e-pre` 和 Vue 的 `v-pre` 一样，让元素的文本内容保持原样：不插值，也不处理转义。它不带值，只能写在有文本内容的元素上（`text`、`button`、`badge`、`link`、`checkbox`、`choice`、`nav_item`、`markdown`）；元素的属性和指令照常生效。

## 组件（import、props 与 slot）

文件的序言位于唯一的根元素之前，只能包含注释、`import` 行和 `define` 块。每个文件都是一个组件：它的标签绘制的就是这个文件的根元素。

```html
<!-- todo_row.ecml -->
import Badge from "./badge.ecml"
define Props {
    todo: Row<todos>,
    tint: Color = $theme.colors.red,
}
define Slots {
    default,
    actions,
}
<layout main_dir="left_to_right">
    <checkbox e-model="todo.done" />
    <slot />
    <slot name="actions"><text>No actions</text></slot>
</layout>
```

- `import Name from "./path.ecml"`：一行一个，不加分号。路径相对于写 import 的文件，以 `./` 或 `../` 开头，按字面规范化（不解析符号链接），因此每个文件只有一个名字。以包名开头的路径（如 `"egcpkg_dnd/draggable.ecml"`）指向已注册的包里的文件（见“包”）。名字由作者决定，只要不是内置标签（见 `template/registry.rs` 的 `BUILT_INS`）即可，不做规范化，也不要求和文件名一致。同一个文件里重复导入同一个名字会报错。
- `define Props { ... }` 和 `define Slots { ... }`：每种最多一个，和 import 的先后顺序不限；其他 `define` 名字一律报错，把这个关键字留给以后的块。各项用逗号分隔，结尾逗号可写可不写，块内可以写注释。根文件两者都不能声明，因为 `View::show` 既不传 props 也不填 slot。
- prop 写成 `name: Type`，可以跟 `= 字面量` 作为默认值；没有默认值的 prop 是必填的。类型必须显式写出，和 Rust 一样：`String`、`bool`、`i8`、`u8`、`i32`、`i64`、`u64`、`f32`、`icon`、`Color`（`$theme.colors.<scale>` 色阶，和 button 的 `color` 一样，对应 Rust 的 `theme::Color`）、`Color32`（一个 `$theme` 颜色）、`&mut T`（供 `e-model` 写入的值）、`fn()`（handler）、`Validator`（校验函数，供 `<field validate>` 使用）、`Row<list>` 和 `List<list>`（已注册列表的一行或整个列表；子列表写成 `Row<projects.tasks>`），以及 `Option<T>`（见下文）。默认值只能是标量和颜色类型的字面量。`:` 留给类型使用，以后加可选的类型标注不需要新语法。
- 调用方用 `name="..."` 传常量（文本支持插值），其他值用 `:name="..."`。`:` 的值只能是一个名字（包括 `unwrap_or`）或字面量：`bool` 和 `Option<bool>` prop 可以接收条件，其他计算放在 Rust 的 bind 里。实例上写 `@` 属性会报错，handler 通过 `fn()` prop 传入。
- prop 是编译期解析的别名，而不是副本。`&mut` prop 就是调用方的可写路径，`fn()` prop 是调用方的 handler，`Row` prop 是调用方的循环行（它的 `Ref::Row` 深度），`bool` prop 是调用方的条件。可写路径可以传给 `T` prop，就像 `&mut` 可以当 `&` 用；传给 `&mut T` 的必须是可写路径。类型在传入处（按调用方的注册）和使用处（按声明的类型）都严格检查。`Row`/`List` 类型按注册的列表比较，所以 `projects.tasks` 的行不是 `Row<todos>`。
- `Validator` prop 是调用方的校验函数：注册的校验函数、行校验函数（`:rule="todo.title_ok"`，按调用方的行校验），或者另一个 `Validator` prop，总是用 `:rule="..."` 传名字。组件里只能用在 `<field validate="rule">` 上，或者继续往下传。它的签名是固定的，和 `.validator`、`FormField::validate` 一样是 `Result<(), String>`，所以类型写成一个名字，而不是作者可以随意改写的函数类型。
- `Option<T>` prop 沿用“可选值与 none”：对调用方它是可选目标，在组件里它是 `Option` 值。`T` 可以是 `String`、`bool`、数字类型、`icon`、`fn()` 或 `Validator`；颜色（用默认值）、`&mut`、`Row` 和 `List` 会报错。
  - 调用方可以不写，也可以写 `:name="none"`；它不能写 `= 默认值`，因为不写就是 none。传 `T` 的值、字面量或 binding 时自动包成 `Some`，`Option<T>` 的 binding 原样传入。`Option<bool>` 接受条件，只写名字（`<Item task />`）表示 `Some(true)`。
  - 组件里，它只能用在 `Option` binding 能用的地方：可选属性、Rust 控件的 `Option<T>` prop 和其他 `Option` prop。`Option<fn()>` 用在事件上（`@click="on_click"`，none 时没有 handler），`Option<Validator>` 用在 `validate` 上（none 时字段不校验，所以也不必放在 `<form>` 里）。插值、条件、必填属性、Rust 控件的 handler 和 `Validator` prop 都不直接接受它：要和 `none` 或某个值比较，或者用 `unwrap_or` 给它一个值（见“比较与 unwrap_or”）。`Option<bool>` 是 none、true、false 三个值，所以它本身不是条件：写 `task == true` 或 `task.unwrap_or(false)`。
  - 没有传的 prop 在编译期就已确定，运行时没有开销：对应的属性、事件或 `validate` 直接不存在。只有 `Option` binding 要每个 pass 判断，和其他可选属性一样。

```html
define Props {
    label: String,
    value: &mut String,
    rule: Option<Validator>,
    placeholder: Option<String>,
}
<field :label="label" validate="rule">
    <text_edit e-model="value" :hint_text="placeholder" />
</field>
```
- 作用域：一个 frame（根文件或一个实例）先看自己的 props，再看 View 的注册项。prop 会遮蔽同名注册项；循环别名不能和两者重名。循环别名和 `$contains_*` 的 id 只在写它们的 frame 中解析；组件看不到调用方的循环变量，只能通过 props 拿到。
- 身份：每个实例都会给它内部写的 id 加前缀，所以实例之间不会冲突。标签上写了 id 时，前缀是 `<id>.`，而且组件的根元素使用标签上的 id，因此调用方的 `$contains_pointer.<id>` 和 `View::response("<id>")` 看到的是根元素，`View::response("<id>.<inner>")` 看到的是其中的元素。没有 id 时，前缀是实例的结构路径。结构路径在实例路径之下延伸，所以自动 ID 和其他元素一样跟随它。根元素是 template、slot、循环或这类组件的组件，没有自己的区域。
- slot：`<slot />` 绘制默认 slot，`<slot name="x">` 绘制 slot `x`，都必须在 `define Slots` 中声明。调用方直接写的子元素填充 `default`；标签里直接写的 `<template #x>` 填充 `x`，并且不能带其他属性。填充未声明的 slot、同一个 slot 填两次、零散内容和 `<template #default>` 混用，都会报错。slot 的内容在调用方的 frame 中编译，使用调用方的名字、别名和 id，循环深度也是调用方的；`<slot>` 的子元素是后备内容，在组件的 frame 中编译。每个 slot 最多绘制一次，且不能在组件的 `e-for` 里，这样调用方的 id 保持唯一，slot 内容也不会按行重复。作用域 slot（组件把数据传给内容）留作未来工作，届时给 `define Slots` 的条目加参数即可。
- 循环：每个文件只读一次，所以和 TypeScript 一样，import 可以成环。但绘制不能递归：如果一个实例的文件已经在它的绘制链上，就会报错并给出整条链（`a.ecml → b.ecml → a.ecml`）。slot 内容使用调用方的链，所以调用方可以把一个组件嵌套在它自己的 slot 里。递归组件要等支持递归的列表注册，因为已注册列表的深度是有限的。展开深度最多 32 层，实例总数最多 4096 个。
- 嵌套层数有上限，超过时加载报错，而不是栈溢出：单个文件 64 层，组件展开后总共 128 层。编译和绘制每层递归一次，栈所剩不多时会换到一段新的栈上继续（`stacker`）。Web 的栈不能扩展：release 构建在默认的 1 MB 里容得下 128 层，debug 构建则在大约 70 到 90 层溢出，需要时在该 target 的 `rustflags` 里用 `-C link-arg=-zstack-size=4194304` 加大。
- 组件内部的错误指向组件自己的文件，并依次附上每一层实例的位置：`(in <TodoRow> at todos.ecml:12:9)`。没有任何文件绘制的组件会用占位 props 编译一次，所以错误在首次使用前就会报出来。
- 组件的根元素可以写 `e-for`（View 的根仍然不行）；实例可以写 `e-for`、条件指令、`id` 和 `visible`。


## 类型：enum 与类型文件

模板按 Rust 的方式命名类型。enum 一律是 Rust enum，由应用、包或 egui_component 注册；用 ECML 写的类型文件存放具名的 props 集合。类型在定义处解析；文件里写出的名字在该文件里解析，和 Rust 的 `use` 一样。

```rust
// 包 crate egcpkg_badge 里
#[derive(Clone, Copy, PartialEq, ecml::Enum)]
pub enum Tone { Neutral, Info, Warning, Danger }

pub fn package<S: 'static>() -> Package<S> {
    ecml::package!("ui").enum_type::<Tone>()
}
```

```html
<!-- egcpkg_badge/ui/types.ecml：类型文件，没有根元素 -->
define type BadgeProps {
  tone: Tone = Tone::Neutral,
  label: String,
  icon: Option<icon>,
  on_dismiss: Option<fn()>,
}
```

```html
<!-- egcpkg_badge/ui/badge.ecml：包里的文件不用 import 就能看到 Tone -->
import type { BadgeProps } from "./types.ecml"
define Props { ..BadgeProps }
<frame :fill="tone == Tone::Danger ? $theme.colors.red.l1 : $theme.colors.bg.accent">
  <text>{{ label }}</text>
</frame>
```

```rust
// 应用里
#[derive(Clone, Copy, PartialEq, ecml::Enum)]
enum Status { Draft, Published, Archived }

struct State { status: Status, level: egcpkg_badge::Tone, count: u64 }

View::<State>::builder()
    .enum_type::<Status>()
    .package(egcpkg_badge::package())
    .bind("status", |s| s.status)
    .bind("level", |s| s.level) // Tone 由已注册的包导出
```

```html
<!-- ui/alert_badge.ecml，应用里 -->
import Badge from "egcpkg_badge/badge.ecml"
import type { BadgeProps } from "egcpkg_badge/types.ecml"
import type { Tone } from "egcpkg_badge"
define Props { ..BadgeProps, count: u64 }
<layout>
  <Badge :tone="tone" :label="label" :icon="icon" :on_dismiss="on_dismiss" />
  <text e-if="tone == Tone::Danger">{{ count }}</text>
</layout>
```

**Rust enum**

- `#[derive(ecml::Enum)]` 接受变体不带字段、没有泛型的 enum，并实现 `ecml::Enum` trait：类型名、各变体名，以及和变体之间的转换。之后这个类型就能用在任何值类型能用的地方：`bind`、`model`、行 binding、`Option<T>`、Rust 控件的 prop 和 model（`.prop::<Status>("status")`、`cx.prop::<Status>("status")`）。
- 模板不能定义 enum。只有模板用到的变体集合（例如组件的 tone）也写成 Rust enum，这样每个 enum 都是 binding、Rust 控件和模板共用的同一个类型。`define enum` 会报错并说明这一点。
- `Builder::enum_type::<T>()` 以 Rust 类型名为应用的文件注册 enum，应用的文件不用 import 就能看到，相当于 prelude。
- `Package::enum_type::<T>()` 为包注册 enum：包里的文件不用 import 就能看到；它同时是包的导出，其他文件用 `import type { T } from "<包名>"` 引入。
- egui_component 以包 `egui_component` 的身份注册自己的 enum，例如 `markdown` feature 下的 `Alert`：`import type { Alert } from "egui_component"`。
- binding、行 binding 或控件用到的 enum，必须由应用注册或由已注册的包导出，否则加载报错并提示 `enum_type`。包的控件用包自己的 enum。同一作用域里两个不同的 enum 同名会报错，同一个 enum 注册两次也会报错。

**作用域里的名字**

- 一个文件能看到的只有：所在作用域注册的 enum（应用的或其所在包的），以及它用 `import type` 引入的类型。映射的 Markdown 组件属于自己的作用域，那里不注册任何 enum，所以用到的名字都要 import。
- `import type { A, B } from "path"`：路径是文件时（相对路径或 `"<包名>/path.ecml"`），引入类型文件里的 `define type`；只写包名时（`"egcpkg_badge"`、`"egui_component"`），引入该包注册的 enum。两个包导出同名类型时，用 `import type { Size as BadgeSize } from "egcpkg_badge"` 改名，和 Rust 的 `use a::Size as BadgeSize` 一样。引入目标没有定义或导出的名字、把类型放在组件标签的位置，或用 `import type` 引入组件，都会报错。花括号里的名字可以跨行，路径写在 `}` 所在的行。包不能命名为 `egui_component`。
- 类型在定义处解析。`define type` 字段的类型和组件 prop 的类型都按定义它的文件解析，所以 `..BadgeProps` 会给一个从没写过 `Tone` 的文件带来 `Tone` 类型的 prop，继续用 `:tone="tone"` 往下传也不需要 import。只有要写出 `Tone` 时才需要 import：`Tone::Danger`、`tone: Tone`、`Option<Tone>`。

**类型文件**

- 类型文件是没有根元素的 `.ecml` 文件：只能写注释、`import type` 行和 `define type` 块，其中每个类型都会导出。在有根元素的文件里写 `define type` 会报错，所以组件文件永远只是组件，类型文件也不需要 `export` 关键字。
- `define type Name { field: Type, ... }`：具名的一组 props，写法和 `define Props` 相同，类型和默认值也相同。它是形状，不是值：没有 struct 值，`item.field` 也永远不是类型的字段。

**Props**

- `define Props { ..BadgeProps, count: u64 }` 把一个 `define type` 展开到 props 里，和 Rust 结构体更新语法的 `..base` 一样；展开和字段可以混写，同一个名字出现两次会报错。整组使用也是这样写：`define Props { ..BadgeProps }`；没有 `define Props = T`。
- prop 的类型可以是作用域里的任何 enum，以及它的 `Option` 和 `&mut`。
- 调用方仍然逐个传 prop；像 Vue 的 `v-bind="$props"` 那样一次转发全部 props，暂不计划。

**值**

- 变体写法与 Rust 相同，`Status::Published`，类型就是它所属的 enum：`Status` 和 `Tone` 永远不能比较；写了不存在的变体（如 `Status::Pending`）会报错并列出所有变体。
- enum 只支持 `==` 和 `!=`，没有顺序。`Option<E>` 可以和 `none` 以及变体比较，并用 `unwrap_or(E::X)` 给出默认值。变体可以用在其类型的值能用的任何地方：prop（`tone="Tone::Warning"`，或用 `:tone="..."` 传名字或 `none`）和 Rust 控件的 prop。和其他 prop 一样，enum prop 只接受一个值；要在几个值之间选择，就在 Rust getter 里计算。
- enum 永远不会显示为文本：`{{ status }}` 和图标一样会报错。用 `e-if` 分支，或在 Rust getter 里返回文本。
- 内置属性保持原来的单词：`size="sm"` 不是 enum。

**内置类型**

- 开启 `markdown` feature 时，egui_component 导出 Rust enum `markdown::Alert`（`Note`、`Tip`、`Important`、`Warning`、`Caution`），用 `import type { Alert } from "egui_component"` 引入；类型文件 `egui_component/markdown.ecml` 存放各个映射 Markdown 元素的 props，见 MARKDOWN_DESIGN.zh.md。

**暂不计划**：在模板里定义 enum、`match`、带字段的 enum 变体、struct 值、泛型、enum 的大小比较、内置属性改用 enum，以及一次转发全部 props。

**分阶段。** 三个阶段都已实现。1：Rust enum（derive、`Builder::enum_type`、`Package::enum_type`、值、比较、prop 和控件 prop）。2：类型文件、`define type`、`import type`（类型文件、包的导出、`as`）、展开，以及内置的 `Alert`。3：按 `markdown::ElementKind` 映射 Markdown，prop 跟随 `markdown::Element`，并由类型文件 `egui_component/markdown.ecml` 存放这些 prop（见 MARKDOWN_DESIGN.zh.md）。

## 动态样式

```html
<text :color="todo.done ? $theme.colors.gray.l6 : $theme.colors.fg.base"
      :strikethrough="todo.done">{{ todo.title }}</text>
<button :variant="showing_all ? 'outline' : 'ghost'" color="$theme.colors.red">All</button>
<button :variant="!enabled ? 'ghost' : at_limit ? 'surface' : 'solid'">Chained</button>
```

- 样式属性可以是常量，也可以加 `:` 前缀写表达式。常量是一个裸单词（`variant="ghost"`）、一个主题路径（`color="$theme.colors.gray.l6"`）或一个数字（`width="120.0"`）。同一元素不能同时写 `name` 和 `:name`。
- 表达式语法刻意保持很小：`expr := value | cond "?" value ":" expr`。`value` 是带引号的单词（`'ghost'`，因为属性本身用双引号，所以用单引号）、主题路径、数字（`4`、`8.0`），或类型与属性相符的已注册 binding（`my_icon`、`todo.indent`）；`cond` 是与 `e-if` 相同的条件（用 `&&` 和 `||` 连接的 term）。不含 `?` 的表达式就是一个值；含 `?` 时条件在前，条件可以以 `$contains_pointer` 这类 `$` 名字开头。条件成立时取的值只能是单个值，连写发生在 else 位置，取第一个为真的条件。bool 属性（`underline`、`strikethrough`、`disabled`）接受 `true`/`false`，写成 `:name` 时直接写条件。条件可以包含比较，值可以是 `name.unwrap_or(value)`（见“比较与 unwrap_or”）；不支持算术和其他调用，计算放在 Rust 的 `bind` getter 里。
- `$theme` 是保留关键字，路径与 Rust 的 `Theme` 字段一致：`$theme.colors.<色阶>.<foreground|l0..l9>` 和 `$theme.colors.<bg|fg>.<base|subtle|accent>` 是颜色，`$theme.colors.<色阶>` 是整个色阶（用于 button 的 `color`）。色阶有 primary、gray、red、green、blue、yellow、orange。路径在编译模板时与一张固定的表匹配（不做反射），绘制时在 `Ui` 使用的主题里取值，所以切换明暗主题不需要重新编译。`$theme.text_size.<xxs|xs|sm|md|lg|xl>` 是 `f32`，只有 `font.size` 接受；`$theme.shadow.<popover|dialog>` 是一套阴影，只有 `shadow` 接受。其他 `Theme` 字段暂未开放。
- 每个值都在编译期按属性检查类型：单词必须是该属性的可选值之一，颜色必须是颜色路径，色阶必须是色阶路径，数字必须是属性对应的 egui 类型，binding 的类型必须与属性的值类型一致。图标、数值和文字可以来自 binding；Rust 绑定暂时不能返回颜色、阴影或 variant。
- 目前支持以下属性，均可写常量或 `:` 表达式：
  - text 的 `variant`（`body`、`heading`，默认 `body`；`heading` 是大号加粗的预设）、`size`（主题字号 `xxs`–`xl`）、`font.size`（`f32` 或 `$theme.text_size.*`）、`font.weight`（`thin` … `black`）、`color`、`underline`、`strikethrough`、`truncate`、`selectable`；
  - button 的 `size`、`variant`、`color`、`disabled`、`loading`（两者同时成立时以 disabled 为准）、`spinner_side`（`start`、`end`，默认 `start`：加载转圈放在哪一侧，替换那一侧的图标）；
  - badge 的 `variant`（`solid`、`surface`、`outline`，默认 `solid`）、`color`、`loading`、`spinner_side`，与 button 相同；badge 只有一个尺寸；
  - text_edit 的 `size`、`variant`、`color`、`disabled`、`read_only`、`invalid`、`password`，多行时还有 `desired_rows`、`max_rows`；
  - select 的 `size`、`color`、`disabled`、`invalid`；slider 的 `disabled`；
  - icon_button 的 `size`、`variant`、`color`；
  - switch 的 `size`、`color`、`disabled`；checkbox 的 `size`、`color`、`disabled`、`indeterminate`，以及 `label_style.` 加 text 的 `variant`、`size`、`font.size`、`font.weight`、`color`、`underline`、`strikethrough`；segmented_control 的 `disabled`；
  - field 的 `direction`、`label_width`，以及 `label_style.` 加与 checkbox 相同的属性和 `truncate`；
  - dialog 和 drawer 的 `close_on_escape`、`close_on_backdrop`、`backdrop_color`，以及 `frame.` 加 frame 的属性；dialog 的 `width`、`height`；drawer 的 `side`、`width`、`animation_duration`；
  - icon 的 `color`，与 text 一样是主题颜色；
  - avatar 的 `size`（`sm`、`md`、`lg`，默认 `md`）；
  - link 的 `open`（`same_tab`、`new_tab`、`none`，默认 `same_tab`）、`variant`（`text`、`subtle`，或按钮的 `solid`、`surface`、`outline`、`ghost`，默认 `text`）、色阶 `color`，以及按钮外观时的 `size`；
  - layout 的 `main_wrap`、`main_justify`、`cross_justify`、`take_available_width`、`take_available_height` 和 `disabled`；
  - 数值属性：layout 的尺寸、`item_spacing.x`、`item_spacing.y` 和 `opacity`；frame 的边距、`corner_radius` 和 `stroke.width`；button 和 text_edit 的 `width`；separator 的 `ratio`；progress 的 `value`、`width`、`height`；icon 的 `box_size`、`icon_size`；select 的 `width`、`popup_max_height`；slider 的 `min`、`max`、`step`、`width`；field 的 `label_width`；
  - 文字属性 `hint_text`、`aria_label`、tooltip 的 `text`、`password_toggle_aria_label`、field 的 `label`、avatar 的 `name` 和 `image`、link 的 `href`，以及 text 的 `font.family`（也可写 `label_style.font.family`）；
  - 所有样式字段属性（见“Style 字段”），因此也包括组件的 `font.family`；

  button、badge、icon_button、text_edit、switch 和 checkbox 的 `color` 是色阶，作为 `Some(色阶)` 传给组件的 `XStyle::builder()`。text 的 `variant` 和 `size` 对应 `TextStyle::builder()` 的同名选项：`variant` 设置字号和字重，`size` 再覆盖字号，`font.*` 再覆盖对应的字段，与书写顺序无关。`size` 只接受主题字号的名字，其他字号写在 `font.size` 上。`label_style.` 和 `text.` 下的规则相同。text 的线宽为 1 点，颜色取文字颜色，对应 `TextStyle::underline`/`strikethrough`。`main_dir`、`main_align` 和 `cross_align` 只接受常量。文字属性的静态值按原样作为文字，支持 `{{ }}` 插值，所以可以以 `$` 或数字开头；在 `:hint_text="busy ? 'Saving {{ name }}' : 'Name'"` 中，每个带引号的值都是这样的文字，不带引号的名字把一个 binding 显示为文字。引号内用 `\'` 和 `\\` 表示单引号和反斜杠；`&apos;` 不行，因为解析器在读取表达式之前就已经解码了实体。`font.family` 是字体名，和 `font::set_default` 用的一样；与 Rust 一样，没加载的字体用默认字体绘制，因为字体可能在模板加载之后才加入。
- ECML 没有 `class` 或样式表，也不打算加。要复用样式，就把带样式的元素封装成组件再导入：prop 传值，`&mut` prop 传 model，`fn()` prop 传处理函数，slot 传内容，所以组件能覆盖 class 的用途，而且一个元素的样式只来自它自己的属性或它所在的组件。全应用的默认样式属于用 `egui_component::set_theme` 设置的 Rust `Theme`，不属于模板。
- 表达式在每次绘制元素时求值，读取规则与 `:disabled` 相同：在循环内，缓冲的写入在下一个 pass 才可见。样式不会改变身份。


## Style 字段

```html
<button metrics.min_height="40.0" metrics.corner_radius="20" palette.fill="$theme.colors.red.l6"
        :palette.text_color="busy ? $theme.colors.gray.l6 : $theme.colors.red.foreground">Delete</button>
<select e-model="project" popup_frame.fill="$theme.colors.bg.accent" palette.focus_stroke.width="2.0">...</select>
<card frame.inner_margin="24" frame.inner_margin.top="8">...</card>
```

- 组件有样式结构体的内置标签，都以该结构体的字段作为属性，属性名是用点连接的 Rust 字段路径。先由组件样式的 builder（用 `size`、`variant`、`color`、`framed`）构造样式，再应用标签的其他属性，最后用写了的字段覆盖；没写的字段保留主题的值。每个字段都可以加 `:` 写表达式。
- egui 的值类型在各处的展开方式相同：`Stroke` 展开为 `.width` 和 `.color`；`CornerRadius` 和 `Margin` 可以写整体（所有角或边），也可以用 `.nw`/`.ne`/`.sw`/`.se` 或 `.left`/`.right`/`.top`/`.bottom` 写单个，单个总是覆盖整体，与书写顺序无关；`Shadow` 可以写整体（`$theme.shadow.*` 或 `none`），也可以写 `.offset[0]`、`.offset[1]`、`.blur`、`.spread` 和 `.color`，单个同样覆盖整体；`Frame` 展开为 `inner_margin`、`outer_margin`、`fill`、`stroke`、`corner_radius` 和 `shadow`，与 `<frame>` 相同。颜色是 `$theme` 颜色或 `Color32` prop，长度为 `f32`，圆角、阴影的 `blur` 和 `spread` 为 `u8`，边距和阴影的 `offset` 为 `i8`（见“数值”），`egui::Align` 取 `min`、`center` 或 `max`。`font::Font` 展开为 `font.family`、`font.size` 和 `font.weight`：字体族是文字，和文字属性一样支持插值，名字同 `font::set_default`（`font.family="Inter"`、`:font.family="family"`）；字号是长度或 `$theme.text_size.*`，字重是 `semi_bold` 这样的名字。没加载的字体用默认字体绘制。
- 每个组件开放哪些字段在 `src/ecml/style.rs` 中显式列出，`ecml::style_attributes(tag)` 返回该列表；Rust 新增的字段要加到这里才会开放。有意不开放的：`focus_ring`，由主题统一设置以保证无障碍；select 的 `popup_align`；text 的 `underline` 和 `strikethrough`，保持 bool；以及标签已用同名属性按其他规则接受的字段，如 button 的 `width`、`icon_left`、`variant`。button 的 `content_align` 在 Rust 中是 builder 方法，这里和它的样式字段写在一起。
- 各标签接受的字段：
  - frame：`Frame` 的全部字段，基于 `Frame::new()`；card、field、dialog 和 drawer：`frame.*`；scroll_area：`outer_frame.*` 和 `inner_frame.*`（内容的边距是 `inner_frame.inner_margin`）；
  - button：`metrics.*`（`ButtonMetrics`：`min_height`、`inner_margin`、`icon_size`、`corner_radius`、`icon_spacing`）、`palette.*`（`ButtonPalette`：`fill`、`hover_fill`、`active_fill`、`text_color`、`stroke`）、`font.*` 和 `content_align`；badge：`min_height`、`inner_margin`、`font.*`、`icon_size`、`icon_spacing`、`corner_radius` 和 `palette.*`（`fill`、`text_color`、`stroke`）；icon_button：`width`、`height`、`icon_size`、`corner_radius`、`palette.*`；segmented_control：`selected.*` 和 `unselected.*`（各是一套 button 的字段：`metrics.*`、`palette.*` 和 `font.*`）；link：`font.*`，不论哪种变体都作用于文字、`track_fill`、`track_stroke`、`track_corner_radius`、`track_inner_margin` 和 `item_spacing`；
  - text_edit：`inner_margin`、`min_height`、`corner_radius`、`font.*`、`palette.*`（`InputPalette`：`fill`、`hover_fill`、`focus_fill`、`text_color`、`hint_text_color`、`stroke`、`hover_stroke`、`focus_stroke`、`invalid_stroke`）和 `password_toggle_style.*`（一套 icon_button 的字段）；select：`min_height`、`inner_margin`、`corner_radius`、`font.*`、`icon_size`、`icon_spacing`、`palette.*`（`InputPalette`，弹层打开视为聚焦）、`arrow_icon_size`、`arrow_icon_color`、`popup_gap`、`popup_frame.*`、`item_hover_fill` 和 `item_corner_radius`；
  - avatar：`fill`、`text_color`；progress：`track_fill`、`fill`；slider：`height`、`track_height`、`thumb_radius`、`track_fill`、`fill`、`thumb_fill`、`thumb_stroke`；switch：`height`、`width`、`on_fill`、`off_fill`、`knob_color`；checkbox：`icon_width`、`corner_radius`、`checked_fill`、`stroke`、`check_color`、`icon_spacing`。
- Style 字段不是样式表，只作用于所写的元素。复用请封装成组件（见“动态样式”），应用级的默认值放在 `Theme` 里。

## 数值

数值属性设置 egui 字段，只接受这些字段的 Rust 类型，与写 Rust 代码时一样：

| 类型 | 属性 |
| --- | --- |
| `i8` | Style 字段中的所有边距及其单边（`egui::Margin`），例如 frame 的 `inner_margin`、card 的 `frame.outer_margin.top`；所有 `shadow.offset[0]` 和 `shadow.offset[1]`（`egui::Shadow`） |
| `u8` | Style 字段中的所有 `corner_radius` 及其单角（`egui::CornerRadius`），以及所有 `shadow.blur` 和 `shadow.spread`；多行 text_edit 的 `desired_rows`、`max_rows` |
| `f32` | layout 的 `width`、`min_width`、`max_width`、`height`、`min_height`、`max_height`、`item_spacing.x`、`item_spacing.y`、`opacity`；button 和 text_edit 的 `width`；separator 的 `ratio`；progress 的 `value`、`width`、`height`；icon 的 `box_size`、`icon_size`；select 的 `width`、`popup_max_height`；slider 的 `min`、`max`、`step`、`width`；field 的 `label_width`；dialog 的 `width`、`height`；drawer 的 `width`、`animation_duration`；text 的 `font.size`；Style 字段中的所有长度，如 `height`、`gap` 或某个 `stroke.width` |

- 字面量采用 Rust 的十进制写法：`4`、`-4`、`1_000`、`8.0`、`8.`、`1.5e2`。后缀可选，写了就必须与字段类型一致（`4_i8`、`4i8`、`8.0_f32`），所以在边距上写 `4_i32` 会报错。与 Rust 相同，`f32` 字段必须写浮点字面量（`8.0`，不能写 `8`），整数字段必须写整数。不支持十六进制、八进制和二进制。
- binding 的类型必须与字段完全一致：边距注册为 `i8`，圆角注册为 `u8`，宽度注册为 `f32`。在边距上使用 `i32` 或 `i64` 的 binding 会在加载时报错，并写明需要的类型。类型转换和截断放在 Rust getter 里（`(h / 2.0).clamp(-128.0, 127.0) as i8`）。
- egui 有进一步限制的字段也会检查：尺寸、间距和 Style 字段中的长度（包括 `stroke.width`）必须是有限非负数，`ratio`、`opacity` 和 progress 的 `value` 必须在 0.0 到 1.0 之间。超出范围的字面量无法加载。binding 的值超出范围时，绘制时会截断到合法值（NaN 取最小值），并通过 `last_error()` 在该属性的位置报告，直到之后某个 pass 读到合法值为止。
- 不支持算术。在 Rust 里计算好再 bind 结果；模板只能用条件在字面量和 binding 之间选择。
- 没有内置属性接受 `i32`、`i64` 或 `u64`。它们是 binding、prop 和 Rust 控件 prop 的值类型，可以插值、比较和继续传递；`u64` 字面量不能为负，所以在需要 `u64` 的地方写 `-1` 会在加载时报错。
## 文本输入事件与焦点

```html
<text_edit id="new" e-model="draft" autofocus="true" @submit="add" />
<text_edit e-if="todo.editing" id="edit" e-model="todo.draft" autofocus="true"
           @submit="todo.save" @blur="todo.save" @cancel="todo.cancel" />
```

| 事件 | 有焦点的 text_edit 因以下原因失去焦点时触发 |
| --- | --- |
| `@submit` | Enter（仅单行） |
| `@cancel` | Esc |
| `@blur` | 其他原因，如点击别处或按 Tab |

- 每次失去焦点只触发一个 handler：注册了对应的专用事件就触发它，否则触发 `@blur`。因此 `@submit="save" @blur="save"` 只保存一次；注册了 `@cancel` 时，按 Esc 不会触发 `@blur` 的保存。与浏览器不同，egui 中 Enter 和 Esc 都会结束编辑。检测沿用 egui 的惯用法（`lost_focus()` 加上本帧按下的键），与 `Form` 相同；用于确认输入法组合的 Enter 不会触发提交。egui 会让 `lost_focus()` 连续两帧为真，因此在每帧只有一个 pass 时（如 Web），View 会跳过上一帧已报告过的失焦，除非该输入框在此期间重新获得过焦点；请保留单 pass 回归测试。
- handler 与 `@click` 一样无参数，可以是根 handler，也可以是行 handler（如 `todo.save`）。它们与点击一起在遍历结束后按树顺序执行，且只在每帧第一个 pass 收集；同一帧输入的内容（以及循环中缓冲的写回）会先提交。禁用或只读的输入框不触发事件。
- 带 `@submit` 的 text_edit 按 Enter 后保持焦点（重新请求焦点），因此新建输入框可以连续添加多项。如果 handler 隐藏了该输入框，它在下一个 pass 不再存在，焦点随之结束。不带 `@submit` 时保持 egui 默认行为。
- `autofocus="true"` 在控件出现时请求焦点：View 首次显示、`e-if` 切换到该分支或循环中新增该行时。View 记录上一帧绘制过的 autofocus 控件；保持身份不变的热更新不会重新聚焦。同一帧有多个控件出现时，最后绘制的获得焦点。禁用的输入框不会被聚焦。焦点请求会在下一帧绘制该输入框之前再执行一次：在 Web 上，首次绘制时未获得焦点的输入框可能丢失迟到的焦点请求，因为文本代理只为绘制时已获得焦点的输入框接收键盘输入。
- 多行 text_edit 中 Enter 用于换行，所以不接受 `@submit`；Escape 仍会结束编辑（egui 的多行编辑框按 Escape 也会失去焦点），所以 `@cancel` 和 `@blur` 含义不变。

## 多行 text_edit

```html
<text_edit e-model="note" multiline desired_rows="3" max_rows="8" hint_text="Notes" @blur="save" />
<text_edit e-model="log" multiline :max_rows="none" read_only />
```

- `multiline` 用 `TextEdit::multiline` 而不是 `TextEdit::singleline` 构造输入框。它是一个属性而不是单独的标签，因为 Rust 侧两者用同一个 `TextEdit` 和同一个 `TextEditStyle` 绘制，egui 也是这样。它只接受常量（简写或 `"true"`），因为它决定了其他哪些属性合法。
- `desired_rows` 对应 `TextEdit::desired_rows`，即至少显示的行数；默认 4，与 egui 的 `desired_rows` 默认值一致，必须至少为 1。`max_rows` 对应 `TextEditStyle::max_rows`：不写时保留样式的默认值（5），写 `none` 时跟随内容一直变高，没有上限。超过上限后在框内滚动。两者都是 `u8`，因为 ECML 没有 `usize`；两者都是常量且 `max_rows` 小于 `rows` 时在加载时报错（Rust 侧会静默取较大值）。
- 多行 text_edit 不接受 `password`、`password_toggle_aria_label` 和 `@submit`（Rust 的密码模式只支持单行；Enter 用于换行），单行 text_edit 不接受 `desired_rows` 和 `max_rows`。其他属性，包括 `autofocus` 和其余事件，两种模式都可以用。

## 指针状态与可见性

```html
<layout e-for="todo in todos" id="todo" main_dir="left_to_right">
    <text>{{ todo.title }}</text>
    <button :visible="$contains_pointer.todo || $contains_focus.todo"
            aria_label="Delete {{ todo.title }}" @click="todo.remove">Delete</button>
</layout>
```

- `$contains_pointer.<id>` 是内置条件，凡是可以写 bool 名字的地方都能用（`e-if`、`:disabled`、`:visible`、bool 属性以及样式表达式中的 `cond ?`），也可以用 `!` 取反。它对应 egui 的 `Response::contains_pointer()`：鼠标在该元素的区域内时为真，在其中的子控件上也算。egui 的 `hovered()` 在子控件上为假，一行里的按钮会在鼠标移到它上面时立刻消失。
- 即时模式下，元素的区域要画完才知道，所以 View 在每次 show 时记录所有带 id 的元素的区域，条件用上一次记录的区域和本帧的鼠标位置比较（`Context::rect_contains_pointer`）。祖先、前面和后面的元素都按同样方式工作，都晚一帧；鼠标移动时 egui 会重画，所以看不出延迟。上一次 show 没画出的元素（新出现的、被 `e-if` 隐藏的）结果为假。
- id 在使用条件的位置必须对应唯一的元素：要么在循环外，要么在同样包含这个条件的循环里（同一行；嵌套循环的外层行也可以）。在循环外或另一个循环里引用某个循环里的元素，会在编译期报错；未知 id、template 和 slot（没有自己的区域）以及其他 `$` 名字也会报错。
- 反馈循环：如果由 `$contains_pointer` 引起的变化会移动或改变它所读取的元素（例如用 `e-if` 在它前面插入元素，或换成更宽的 variant），元素可能离开鼠标，条件变为假，布局恢复，鼠标又落在元素上，于是每帧来回闪烁。这类变化应保持不影响布局：用 `:visible` 代替 `e-if`，改颜色或换尺寸相同的 variant。
- 所有元素（包括 template）都支持 `visible`/`:visible`。为假时元素仍占位置，但不绘制也不响应，与 egui 的 `Ui::set_invisible` 相同（CSS 的 `visibility: hidden`）；`e-if` 则移除元素（CSS 的 `display: none`）。不可见的控件同时也是禁用的，不能获得焦点；只在 hover 时显示的控件，除非条件里也用了 `$contains_focus`，否则无法用键盘访问。
- `$contains_focus.<id>` 在键盘焦点位于该元素内的控件上时为真，类似 CSS 的 `:focus-within`，id 规则与 `$contains_pointer` 相同。绘制时，View 会记录每个带 id 的元素内是否有控件 `has_focus()`，条件读取上一次 show 的结果，晚一帧。写成 `:visible="$contains_pointer.row || $contains_focus.row"` 时，Tab 到这一行的第一个控件就会显示隐藏的控件，再按一次 Tab 就能到达它；Tab 离开这一行后它再次隐藏。被隐藏的控件不能是这一行唯一可聚焦的控件，否则焦点永远进不了这一行。
- 不可见的控件仍然有 AccessKit 节点，并标记为禁用：egui 会给每个可聚焦的控件建节点，也没有提供把它移出无障碍树的方法。会列出控件的读屏器可能把隐藏的控件显示为不可用。
- 应用也可以在 Rust 里读取上一次 show 的 response：循环外的元素用 `View::response(id)`，在 `show` 之前复制到 state，再用 `.bind` 暴露。行内元素的 response 暂未公开。

## text 的点击事件

```html
<text id="title" @double_click="todo.edit">{{ todo.title }}</text>
```

- text 上的 `@click` 和 `@double_click` 对应 egui 的 `Response::clicked()` 和 `double_clicked()`，名字跟随 egui，而不是 HTML 的 `dblclick`。handler 不带参数，执行方式与 button 的 `@click` 相同：可以是根或行 handler，在遍历结束后、只在每帧的第一个 pass 执行。
- 带任一事件的 text 用 `Text::selectable(false)` 和 `.sense(Sense::click())` 绘制，所以双击不会同时选中单词。没有事件的 text 保持 egui 默认：`Sense::hover()`，是否可选中跟随 `ui` 的 `style.interaction.selectable_labels`（默认可选中），写了 `selectable` 则以它为准。所以 Rust 控件在自己的 `Ui` 里关掉 `selectable_labels`，slot 里的文字就不会抢走点击。`selectable` 与事件同时出现会在编译期报错，因为可点击的 text 永远不能选中。ECML 不提供 `sense` 属性，由事件决定。
- egui 把双击的第二次松开也报告为一次点击，所以双击会触发两次 `@click` 和一次 `@double_click`，与浏览器的 click、click、dblclick 一致。同一帧内 `@click` 先执行。单击不会为了区分双击而延迟；需要单击什么都不做时，只绑定 `@double_click`。
- 可点击的 text 可以用 Tab 获得焦点：按 Space 或 Enter 触发 `@click`（egui 的模拟点击），egui 用下划线标示焦点。双击没有对应的键盘操作，所以要配合另一个控件，比如 todo app 里的 Edit 按钮。
- 三击、右键点击和其他事件暂不支持；以后按同样方式、使用 egui 的名字添加。

## 图标

```rust
View::<State>::builder()
    .bind("heart", |_| icon::lucide::HEART)
    .bind("heart_off", |_| icon::lucide::HEART_OFF)
    .list("todos", read, find, key, |row| row.bind("icon", |_, t| t.icon.clone()))
```

```html
<button :icon_left="liked ? heart : heart_off" @click="toggle_like">Like</button>
<button variant="ghost" :icon_left="settings" aria_label="Settings" />
```

- 图标和 String、bool 一样是一种值类型：`.bind()`（或行的 `.bind()`）返回 `egui::ImageSource<'static>` 即可注册，所以内置的 `ICONS`、Lucide 常量和应用自己用 `include_image!` 引入的 SVG 都能用。模板只能引用图标的名字，不能构造图标。
- button 和 badge 的 `:icon_left` 和 `:icon_right` 接受一个图标 binding，或在两者之间选择的 `cond ? a : b` 表达式，映射到 `Button::icon_left`/`icon_right`（badge 则是 `Badge` 的同名方法）。静态写法（`icon_left="heart"`）会报错，因为图标只能来自 binding；非图标类型的 binding 和带引号的单词也会报错。
- icon_button 和 icon 的图像来自必填的 `:icon`，规则相同，映射到 `IconButton::new` 和 `Icon::new` 的 `icon` 参数。
- 模板不提供类似 `$theme` 的内置 `$icons` 路径：列出全部 Lucide 图标的名字表会把所有图标都链接进二进制，而 binding 只会链接应用实际用到的图标。
- 图标不能作为文字显示：`{{ heart }}` 会在编译期报错。
- 标签为空的 button 必须写 `aria_label`，否则读屏器无法为它命名；这在编译模板时检查。只有插值的标签也算有文字。
- `Value::Icon` 按 URI 比较，与 egui 加载图标的方式一致。由于 `ImageSource` 没有实现 `Eq`，`Value` 也不再实现 `Eq`。

## 无障碍名称

```html
<checkbox e-model="todo.done" aria_label="{{ todo.title }}" />
<button aria_label="Delete {{ todo.title }}" @click="todo.remove">Delete</button>
<switch e-model="dark" aria_label="Dark mode" />
```

- button、badge、checkbox、switch、icon、progress、select、slider 和 text_edit 上的 `aria_label` 映射到组件的 `aria_label` 方法，icon_button 上的映射到 `IconButton::new` 的 `aria_label` 参数，所以在 icon_button 上必填。它是读屏器读出的名称，替代可见文字，与 HTML 的 `aria-label` 相同，不会被绘制。可见文字不够明确（很多行都是“Delete”）或没有可见文字（没有内容的 checkbox、switch、没有可见标签的输入框）时使用。text_edit 的 `hint_text` 不是名称：它作为占位文字提供给读屏器，输入内容后就不再显示。select 的名称会和当前选中的文字一起读出，选中的文字仍是它的值。
- 它与 `hint_text` 一样支持插值，`:aria_label` 可以按条件在几段文字之间选择（见“动态样式”）。
- 没有 `aria_label` 的 icon 是装饰性的，读屏器会跳过；有名称时作为图像读出。进度条的名称会和百分比一起读出。
- avatar 用必填的 `name` 作为名称，映射到 `Avatar::new` 的 `name` 参数：作为图像读出，有 `@click` 处理时作为按钮读出。可选的 `image` 可以是 egui 加载器支持的任意图片 URI；加载完成之前，或图片加载失败时，显示名字的首字母：

  ```html
  <avatar :image="m.avatar" name="{{ m.sender }}" size="sm" @click="m.open_profile" />
  ```
- badge 读出它的文字，或者 `aria_label`；与 button 一样，只有图标时必须写 `aria_label`。没有 `@click` 时它是文字；有 `@click` 处理时，与 avatar 一样变成 Tab 能到达的按钮（见“Badge”）。
- navigation 是导航地标，名称是必填的 `aria_label`；每个 `<nav_item>` 读作链接，名称是它的文字（见“Navigation”）。
- link 读作链接，名称是它的文字；没有文字时必须写 `aria_label`。必填的 `href` 映射到 `Link::new` 的 `href`，`open` 映射到 `Link::open`：`none` 不打开，由 `@click` 自己处理；其他情况下 `@click` 与打开链接同时执行：

  ```html
  <link href="https://docs.rs/egui" open="new_tab" :icon_right="external_link">egui docs</link>
  ```
- 其他元素不接受它：text 本身就会被读出，layout 和 template 不绘制控件。可见标签通过 `<field>` 为控件命名（见“Field”），也能为 segmented_control 整组命名；不在 field 里时整组没有名称，每个选项按自己的文字读出。其他 ARIA 属性留作未来工作。

## Tooltip

```html
<tooltip text="Delete">
    <icon_button :icon="trash" aria_label="Delete {{ todo.title }}" @click="todo.remove" />
</tooltip>
<tooltip :text="enabled ? 'Turn off' : none">
    <switch e-model="enabled" aria_label="Enabled" />
</tooltip>
```

- `<tooltip>` 正好包裹一个元素，并在原位置绘制它，然后把这个元素的 response 交给 `Tooltip::new`，在其中显示 `text`，文字使用主题的默认文字样式，外观使用 `TooltipStyle::builder()`。与 Rust 组件相同，元素被悬停或获得键盘焦点时显示，按 Esc 隐藏。被包裹的元素保留自己的 id、事件和读屏名称。
- 它是包裹式标签而不是属性，这样任何元素（按钮、徽章、文字、Rust 控件）都能加提示，不必每个标签都接受这个属性，以后更丰富的内容也能用插槽加进来。因为 Rust 的 tooltip 附着在一个 response 上、自身不占位置，所以它正好包一个元素。`template`、`slot`、`dialog` 和 `drawer` 自身不占位置，不能被包裹。被包裹的元素不接受 `e-if`、`e-else-if`、`e-else` 和 `e-for`，这些写在 `<tooltip>` 上。
- `text` 必填，支持插值。它是可选目标，所以 `:text` 可以是 `none` 或值为 `None` 的 binding，这时元素没有提示。内容暂时只能是文字；更丰富的内容会是插槽，留作未来工作。
- 它取代了 button、icon_button 和 Rust 控件以前接受的 `tooltip` 属性；旧属性已删除，没有弃用过渡期。

## Badge

```html
<badge variant="surface" color="$theme.colors.green" :icon_left="check">Done</badge>
<badge variant="outline" :loading="syncing" spinner_side="end">Syncing</badge>
<badge variant="outline" @click="clear_filter">Status: {{ status }}</badge>
```

- `<badge>` 对应 `Badge`。元素内的文字（支持插值）是徽章文字；`variant`（`solid`，默认，`surface` 或 `outline`）和 `color`（色阶）与 button 一样，用来构造 `BadgeStyle::builder()`。`:icon_left` 和 `:icon_right` 的写法与 button 相同，只有图标的徽章必须写 `aria_label`。
- `loading` 和 `spinner_side`（`start`，默认，或 `end`）映射到 `Badge` 的同名方法。徽章只有一种尺寸，所以没有 `size`；高度、内边距和文字用样式字段修改（见“Style 字段”）。
- 徽章只用来显示：它的 `sense` 保持 `Sense::hover()`。与 avatar 一样，写了 `@click` 就变成按钮：设置 `Sense::click()`，Tab 能到达，读屏器读作按钮，点击时执行处理函数。
- 要给它加提示，把它包在 `<tooltip>` 里（见“Tooltip”）。

## Navigation

```html
<text size="xs" color="$theme.colors.fg.subtle">Getting started</text>
<navigation e-model="page" aria_label="Getting started">
    <nav_item value="intro">Introduction</nav_item>
    <nav_item e-for="p in guides" :value="p.slug">{{ p.title }}</nav_item>
</navigation>
```

- `<navigation>` 对应 `Navigation`，名称是必填的 `aria_label`；每个 `<nav_item>` 对应一个 `NavigationItem`。无论父元素是什么方向，导航项都按整行宽度纵向排列。
- `e-model` 与 select 一样接受 `String` model。`value` 等于 model 的那一项是当前项；点击其他项会写入它的 value。路由在 model 的 Rust setter 里处理。`current_kind`（`page`，默认，`location` 或 `step`）映射到 `NavigationItem::current_kind`，读法与 HTML 的 `aria-current` 相同。
- `<nav_item>` 遵循“选项（choice）”的规则：`value` 或 `:value`，元素内的文字是标签（必填），可以写 `e-for`、`e-if`、用 `<template>` 分组，也检查重复值。它和 `<choice>` 是两个标签，因为导航项读作链接而不是表单选项，并且只能写在 navigation 里。
- 分组标题不是导航项：标题写成 `<text>`，每组写一个 `<navigation>`，几组共用同一个 model。
- 样式字段是 `min_height`、`inner_margin`、`corner_radius`、`selected_fill`、`hover_fill`、`selected_hover_fill` 和 `selected_text_color`；导航项的文字在 `text.` 下接受 `<text>` 的属性（`text.variant`、`text.size`、`text.font.size`、`text.font.weight`、`text.color`、`text.font.family`），与 field 的 `label_style.` 相同。

## Segmented control

```html
<segmented_control e-model="filter">
    <choice value="all">All {{ total }}</choice>
    <choice value="active">Active</choice>
</segmented_control>
```

- `e-model` 接受 `String` model。每个选项对应 `SegmentedControl::new` 的 `choices` 参数中的一项；选项的写法见“选项（choice）”。绘制时按位置区分选项。
- model 与所有 value 都不匹配时没有选项被选中；此时分组的 Tab 停靠点是第一个选项，与 Rust 相同。只有选项被激活时才会写入 model。
- Rust 枚举在 binding 的 getter 和 setter 里转换；ECML 没有枚举值。
- 选项可以写 `:icon`（图标 binding 或 `cond ? a : b`），对应 `Choice::icon`：图标画在文字前面。有图标而没有文字时对应 `Choice::icon_only`，是一个正方形，必须写 `aria_label` 作为读屏器读的名字；某一帧图标为 `none` 时，把这个标签当作文字显示。有文字的选项以文字为名，不接受 `aria_label`。纯图标、图标加文字和纯文字的选项可以放在同一组里。
- `color` 设置指示块的色阶（`SegmentedControlStyle::builder()`，默认 primary），`animation` 设置 `SegmentedControlStyle::animation`：`smooth`、`snappy`（默认）、`bouncy` 或 `none`。两者都可以加冒号写表达式。

## 选项（choice）

```html
<select e-model="project" hint_text="Pick a project">
    <choice value="">All projects</choice>
    <choice e-for="p in projects" :value="p.id">{{ p.name }}</choice>
    <template e-for="m in members">
        <choice e-if="m.active" :value="m.id">{{ m.name }}</choice>
    </template>
</select>
```

segmented_control 和 select 的选项使用同一套规则：

- `<choice>` 不是组件，只能写在 segmented_control 或 select 中。`value` 是选中它时写入 model 的 String，可以是常量（支持插值），也可以用 `:value` 写 String binding 或 `cond ? 'a' : 'b'`；元素内的文字（支持插值）是标签。`<choice>` 只能包含文字，不接受 `id` 和 `visible`。只有 segmented_control 的选项接受 `:icon` 和 `aria_label`，见“Segmented control”。
- `<choice>` 可以写 `e-for`、`e-if`、`e-else-if` 和 `e-else`，与 Vue 的 `<option v-for>` 相同：`e-for` 重复 `<choice>` 自身，别名在它的属性和文字中可用。与其他元素一样，`e-for` 和条件指令不能写在同一个元素上；需要按行筛选时，在 Rust 的列表读取函数中过滤，或用外层的 `<template e-for>` 包住带 `e-if` 的 `<choice>`。
- 容器中只能包含 `<choice>`，以及只包含 `<choice>` 的 `<template>`（可以嵌套）。这里的 `<template>` 只用于分组和指令，不接受 `id` 和 `visible`。容器至少要写一个 `<choice>` 元素，但运行时可以没有选项（例如列表为空）。
- 同一层中无条件的常量 value 重复会在加载时报错。其他重复（来自循环、binding 或条件分支）只能在运行时发现：只保留第一个，其余跳过，并通过错误窗口和 `last_error()` 报告，规则与列表的重复 key 相同。

## Select

```html
<select e-model="priority" size="sm" width="200.0" hint_text="Choose a priority" :invalid="missing_priority">
    <choice value="low">Low</choice>
    <choice value="high">High</choice>
</select>
```

- 映射到 `Select`，弹出菜单中的每一项用 `SelectItem` 绘制。选项的写法见“选项（choice）”。
- `e-model` 接受 `String` 或 `Option<String>` model。触发器显示与 model 匹配的选项的标签；没有匹配的选项（或 model 为 `None`）时显示 placeholder。选中一项时写入它的 value（`Option<String>` 时写入 `Some`），然后关闭弹出菜单。select 自身不会写入 `None`；需要清除时，用 handler 或其他控件修改状态。
- `size`（`xs`、`sm`、`md`、`lg`，映射 `SelectSize`）和 `color`（色阶）传给 `SelectStyle::builder()`。`width` 映射 `SelectStyle::width`，是可选属性，可以写 `none`；`popup_max_height` 是 f32，映射 `SelectStyle::popup_max_height`。
- `hint_text`（文字，支持插值，默认是 Rust 的 "Select..."）、`disabled`（通过 `ui.add_enabled`）和 `invalid`（`Select::invalid`）可以写 `:` 表达式，bool 属性可以用简写。`popup_close_behavior` 暂不开放：选中后总是关闭弹出菜单。
- 弹出菜单的 id 由元素的 ECML 身份派生，所以多个 select（包括循环中的）互不干扰。键盘导航沿用 Rust 组件的实现。
- `aria_label` 映射到 `Select::aria_label`，见“无障碍名称”。

## Slider

```html
<slider e-model="volume" min="0.0" max="100.0" step="1.0" width="200.0" aria_label="Volume" />
<slider e-model="ratio" :min="lo" :max="hi" :disabled="locked" />
```

- 它映射到 `Slider`。`e-model` 只接受 `f32` model，因为 `Slider::new` 接受的是 `&mut f32`；其他数值类型请在 model 的 getter 和 setter 里转换。
- `min` 和 `max` 是必填的 f32 属性，组成 `range` 参数，与 egui 的 `Slider::new` 一样。常量的 `max` 不大于 `min` 时无法加载；binding 的值出现这种情况时通过 `last_error()` 报告，滑块和 Rust 侧一样不再响应。绘制时会把 model 截断到范围内并写回，与 Rust 一致。
- `step` 对应 `Slider::step`，即步长，拖动和方向键都只能选到整步的值：必须是大于 0 的 f32（binding 为 0 时报告错误，并按没有 step 处理）。与 Rust 一样，在别处写入 model 的值不会对齐到 step。`width` 对应 `SliderStyle::width`，它不是 `Option`，所以不接受 `none`；不写时保留样式的默认值。
- `disabled` 用 `ui.add_enabled` 添加滑块，`aria_label` 映射到 `Slider::aria_label`。滑块不触发事件：与 switch 和 checkbox 一样只写入 model。要显示当前值，用 `{{ }}` 文字。

## Field

```html
<field label="Name"><text_edit e-model="name" /></field>
<field label="Volume" direction="vertical" label_style.size="sm">
    <slider e-model="volume" min="0.0" max="1.0" />
</field>
<field label="Notify {{ user }}" label_width="160.0"><switch e-model="notify" /></field>
```

- 映射到 `Field`：一个标签，后面跟一个控件。标签为读屏器命名控件（`labelled_by`，相当于 `<label for>`），点击标签会聚焦控件；switch 和 checkbox 还会切换，切换发生在下一帧的第一个 pass，这样写入落在 ECML 应用交互的那个 pass。
- `label` 是必填的文字，与 `aria_label` 一样支持插值，也可以用 `:label` 在几段文字之间选择。`direction` 为 `horizontal`（默认，标签在左）或 `vertical`（标签在上），对应 Rust 的 `FieldDirection`。`label_width` 是 f32，映射到 `Style::label_width`，默认 120.0；方向是常量 vertical 时写它会加载报错，因为只有水平方向的标签有宽度。`label_style.*` 设置标签样式（见“语言与命名约定”），其中没有 `selectable`：标签始终不可选中，点击才能传给控件。
- 子元素必须正好是一个控件：text_edit、select、slider、switch、checkbox、segmented_control，或 Rust 控件（`x-` 标签），被关联的是它返回的 response。field 每个 pass 都绘制这个控件，所以它不接受 `e-if`、`e-else-if`、`e-else` 和 `e-for`，请写在 `<field>` 上。可以写 `visible`，因为隐藏的控件仍有 response。其他标签、引入的组件、slot 和文字内容都会加载报错。
- 与 HTML 一样，控件自己的名称优先：控件上的 `aria_label` 或 checkbox 的文字会代替 field 标签作为读出的名称。

## Form

```html
<form id="signup" @submit="sign_up" @reset="clear">
    <field label="Email" validate="email_valid"><text_edit e-model="email" /></field>
    <button @click="$submit">Sign up</button>
</form>
<button @click="$submit.signup">Sign up</button>
```

- 映射到 `crate::form`，相当于 `Form::show`：状态本身就是草稿，控件照常通过 `e-model` 写入，View 不另存一份草稿。重置后恢复草稿是 Rust 的事，所以 `@reset` 交给应用处理。`FormState` 存在 egui memory 里，key 是表单的 ECML 身份（循环里再加上行 key）加上 `"ecml_form"`。`FormUi` 持有自己的 `FormState`，所以运行时在遍历期间把正在绘制的表单放在一个栈上。
- 校验函数用 `.validator(name, |s| -> Result<(), String>)` 注册，行的校验函数用 `RowBuilder::validator(name, |s, row| ...)` 注册。它们有自己的命名空间，只有 `validate` 会用到，通过 `Validator` prop 传给组件。和 getter 一样，校验函数每个 pass 都会执行，不应有副作用。
- `<field validate="...">` 必须写在 `<form>` 里（组件展开和 slot 内容都算），否则加载报错。字段按带 `validate` 和 `error_ui` 的 `FormUi::field` 处理：先画出控件，再在同一个 pass 校验状态。key 是 field 的 ECML 身份，所以循环里的每一行各自校验。field 显示错误时，错误文字画在 field 下方；字段里的 text_edit 或 select 会和模板里写的 `invalid` 取「或」后标红，Rust 控件则通过 `cx.invalid()` 得知。被 `e-if` 隐藏的字段不参与校验。
- `$submit` 和 `$reset` 是内置处理函数，用法与 `$close` 相同。直接写在 `@` 属性上时，不带 id 的写法必须在 `<form>` 里，作用于所在的表单；带 id 的写法 `$submit.<id>` 和 `$reset.<id>` 可以写在任何地方，但 id 必须指向同一帧（同一文件）里的 `<form>`，规则与 `$contains_pointer.<id>` 相同，循环里只能指向同一行。处理函数在遍历时执行：如果目标表单正在绘制（按钮在表单里），这一 pass 就生效；否则写入 memory 中的 `FormState`，等表单下一次显示时生效。
- 只有帧的第一个 pass 会把 `FormState` 写回 memory，`@submit` 和 `@reset` 也只在第一个 pass 排队。这样，第一个 pass 末尾才发出的请求会留到下一帧的第一个 pass 处理，不会被不执行 handler 的后续 pass 消耗掉。`submit_on_enter` 映射到 `Form::submit_on_enter`，默认 `true`。表单不能嵌套。

## Dialog and drawer

```html
<dialog e-model="confirm_open" title="Delete {{ todo.title }}?" width="360.0">
    <text>This cannot be undone.</text>
    <template #footer>
        <layout main_dir="right_to_left" item_spacing.x="8.0">
            <button color="$theme.colors.red" @click="delete">Delete</button>
            <button variant="ghost" @click="$close">Cancel</button>
        </layout>
    </template>
</dialog>

<drawer e-model="filters_open" side="left" aria_label="Filters">
    <template #header><text variant="heading">Filters</text></template>
    <field label="Done"><switch e-model="hide_done" /></field>
</drawer>
```

- `<dialog>` 映射到 `Dialog`，`<drawer>` 映射到 `Drawer`，body、header 和 footer 是它们的闭包。运行时每个 pass 都用 model 的值调用它们，所以 drawer 的退出动画不需要模板做任何事。
- `e-model` 必填，接受可写的 bool。每种关闭请求（Escape、点击遮罩、标题栏的关闭按钮、`$close`）都会写入一次 `false`，与其他 model 写入一样只在帧的第一个 pass 写入。setter 忽略 `false` 就能让模态框保持打开，模板就是这样否决关闭的，例如还有未保存的修改时；setter 只收到 `false`，不知道关闭原因。打开就是写入 `true`，通常来自处理函数。
- slot 的写法与组件相同：散放的子元素是 body，会滚动；`<template #footer>` 是 footer；`<template #header>` 是 header。写 `title`（支持插值，或 `:title`）则改为绘制模态框自带的标题栏（`Dialog::title`），它同时为模态框给读屏器命名；`title` 与 `#header` 同时写会加载报错。没有 `title` 时必须写 `aria_label`（映射到 `Dialog::aria_label`），模态框因此不会没有名字：两者都没有会加载报错。`close_aria_label` 映射到 `Dialog::close_aria_label`，需要 `title`；`#header` 自己绘制按钮。其他 slot 名会加载报错。
- `close_on_escape` 和 `close_on_backdrop` 映射到同名的 builder 方法，默认 `true`，支持 bool 简写和 `:`。`backdrop_color` 是一个 `$theme` 颜色。`frame.*` 接受 `<frame>` 的属性（见“Style 字段”）：写了的字段覆盖主题的 frame。dialog 的 `width` 和 `height` 设置 `Dialog::width` 和 `Dialog::height`，接受 `none`，即 0.0，随内容大小。drawer 的 `side` 为 `left` 或 `right`（默认），`width` 是面板宽度，`animation_duration` 是滑动时长（秒）。
- `$close` 是内置处理函数，凡是能写处理函数的地方都能用（`@click` 等 `@` 属性、`fn()` prop）：它关闭绘制它的最内层 dialog 或 drawer，走的是同一个写入 `false` 的路径。直接写在 `@` 属性上时，它在模板里必须位于 `<dialog>` 或 `<drawer>` 之内（组件展开和 slot 内容都算）；传给 `fn()` prop 时不检查，因为组件可能把它画在自己的模态框里。不在任何模态框里时它什么也不做。
- 两者在所写位置都不占空间，所以不接受 `visible`；`e-if`、`e-for` 和 `id` 与其他元素相同。有 `id` 时，打开期间 `View::response(id)` 和 `$contains_*` 看到的是模态框的区域。内容保持自己的身份，所以内部的 id 与其他地方写法相同。

## Scroll area

```html
<scroll_area id="todo_list" max_height="240.0" inner_frame.inner_margin="8">
    <layout e-for="todo in todos" id="row" main_dir="left_to_right" item_spacing.x="8.0">
        <checkbox e-model="todo.done" aria_label="{{ todo.title }}" />
        <text>{{ todo.title }}</text>
    </layout>
</scroll_area>
<scroll_area framed scroll_axes="both" :max_height="compact ? 160.0 : none">...</scroll_area>
```

- 映射到 `ScrollArea`。默认使用 `ScrollAreaStyle::builder().build(ui)`，没有外框和内边距；写 `framed` 时使用 `builder().framed(true).build(ui)`，即卡片外框和 4 点内边距。`framed` 只接受常量，因为它决定的是使用哪个构造函数。
- `scroll_axes` 映射 `ScrollAxes`：`vertical`（默认）、`horizontal`、`both`。与 `main_dir` 相同，只接受常量。
- `max_height` 和 `min_height` 是 f32，映射 `ScrollArea` 上同名的 `Option<f32>` 设置，所以是可选属性，可以写 `none` 或 `Option<f32>` binding。不写 `max_height` 时，滚动区域最多占满父级剩余的高度。
- `auto_shrink` 同时设置两个方向，`auto_shrink.x` 和 `auto_shrink.y` 覆盖单个方向，映射 `Style::auto_shrink: [bool; 2]`，默认都为 true；都可以写 `:` 条件。
- `outer_frame.*` 和 `inner_frame.*` 是它的两层 frame（见“Style 字段”）：外层绘制边框和背景，`inner_frame.inner_margin` 是内容四周的边距，也就是 Rust 中的 `ScrollAreaStyle::inner_frame`。没写的字段保留主题的值（无框时没有边距，`framed` 为 4）。
- 子元素绘制在滚动内容中，按 egui 默认从上往下排列；需要其他方向时在里面写 `<layout>`。
- 身份：滚动位置保存在 egui memory 中，`id_salt` 是元素的 ECML 身份（显式 id 或结构路径，循环中再加行 key），所以滚动位置跟随元素。修改模板结构时，显式 id 能保留滚动位置。
- 返回整个滚动区域（含外框）的 Response，供 `View::response`、`$contains_pointer` 和 `visible` 使用。没有事件。
- `stick_to_bottom` 映射 `ScrollArea::stick_to_bottom`，默认 false，可以写 `:` 条件。视口在底部时，内容变高后在同一帧里继续停在底部；往上滚动就不再跟随，滚回底部又恢复跟随。跟随时，里面的 `<virtual_list>` 不做锚定，而是保持底部在视口内。
- 滚动区域自己设置偏移时（跟随底部、请求、锚定修正、`ScrollArea::scroll_offset`），会先停掉 egui 的惯性滚动；否则快速滑动之后，惯性会把视口从这个位置带走。
- 它的 Response 每帧保持同一个 id，所以 Rust 可以通过 `View::response(id)` 给它发一次性请求：`scroll_area::scroll_to_bottom(ctx, response.id)` 在它下一次绘制时滚到底部。模板里的按钮运行 handler，由 Rust 的 handler 代码发出请求；ECML 没有对应的属性。请求（`components::request`）按 id 和请求类型保存，同一种请求以最后一次为准，到下一帧结束还没被取走就丢弃。
- 滚到指定位置（`ScrollArea::scroll_offset`）不是属性：作为绑定值时每帧都会强制设置位置。需要时和滚到底部一样做成请求。

## Virtual list

```html
<scroll_area id="messages" max_height="480.0">
    <virtual_list overscan="200.0" estimated_height="40.0">
        <x-message e-for="message in messages" :text="message.text" />
    </virtual_list>
</scroll_area>
```

- 映射到 `VirtualList`：列表从 clip rect 读取视口，只绘制视口附近的行；视口外的行用一次 `add_space` 占位，所以滚动条覆盖所有行。只支持纵向，行从上往下排列。
- 它虚拟化子元素中的 `e-for` 循环，可以直接放置，也可以经过透明节点：`template`、`slot`（所以组件可以包住调用方的循环）和 `e-if`。列表和循环之间的其他元素会拿走窗口，那个循环会全部绘制；不是循环的子元素也照常绘制。
- 行由循环的身份加行 key 区分。每行绘制时测量高度（光标前进量，包括 item spacing），按这个 id 保存；从未绘制的行按已测量行的平均值估算，还没有任何测量时用 `estimated_height`。离开列表的行会从缓存中移除。
- `overscan`（f32，默认 120.0，至少 0.0）表示视口上下各多绘制多远；`estimated_height`（f32，默认 24.0）。两者都只接受常量。
- `anchor`（默认 true，可以写 `:` 条件）在视口上方的行高度变化时保持视口内容不动，与 CSS 的 scroll anchoring 相同：比如某行第一次被测量，或在顶部插入行。帧内的修正移动后面的行；其余部分以整像素滚动外层 `scroll_area`，由它在下一次 pass 开始时应用。只有本库的滚动区域能在帧内移动，所以在其他滚动区域里列表不做锚定。如果前面的行已经画进了视口，本次 pass 会被丢弃，带着修正重新绘制。
- 持有键盘焦点的行即使在视口外也会绘制，以保留焦点。
- 跳过的行只花费 key 的身份哈希和一次缓存查找，不构造 key、scope 或控件。没有返回的 Response，也没有事件。
- 在跟随底部的 `<scroll_area stick_to_bottom>` 里，列表不做锚定；跟随期间保持已测量行的平均高度不变，这样滚动区域要去的底部就是本次 pass 算出的位置。
- 暂不支持：横向列表，以及需要绘制全部条目的 `egcpkg_dnd` sortable。

## 可选值与 none

```rust
View::<State>::builder()
    .bind("selected_name", |s| s.selected.as_ref().map(|p| p.name.clone())) // Option<String>
    .bind("limit", |s| s.limit)                                              // f32
```

```html
<tooltip :text="selected_name">
    <button :icon_left="loading ? none : save_icon">Save</button>
</tooltip>
<button :width="compact ? 96.0 : none">Open</button>
```

- 可选是目标的性质，不是一种新的值：Rust 里为 `Option` 的属性（如 button 的 `icon_left`、`icon_right`、`width`，tooltip 的 `text`，各控件的 `aria_label`，text_edit 的 `hint_text`）和 Rust 控件中声明为 `Option<T>` 的 prop 是可选目标。准确的列表以 schema 为准，在每个属性的说明中标出。
- `none` 是保留字，只能出现在表达式的值位置，表示"没有值"，等同于不写这个属性。它只能用于可选目标；写在必填目标上会在加载时报错。静态写法 `aria_label="none"` 仍然是文字 "none"，只有 `:` 表达式里的裸 `none` 是保留字。
- `.bind()` 和行的 `.bind()` 可以返回 `Option<T>`，`T` 是现有的值类型之一。`BindingValue` 为 `Option<T>` 实现，`ValueKind` 带上是否可选的信息。
- 类型规则保持严格，放宽只有一个方向：
  - `T` 的 binding 或字面量可以用在可选目标上，自动包成 `Some`，就像可写路径可以传给 `T` prop。
  - `Option<T>` 的 binding 只能用在可选目标上，不会自动解包；用在必填目标上会报错。
  - `{{ }}` 插值、`e-if` 和条件中的 term 不直接接受 `Option`。ECML 不定义"空值为假"之类的隐式规则：由模板用 `== none`、和值比较或 `unwrap_or`（见“比较与 unwrap_or”）说明 none 的含义，或者由 Rust getter 决定。正因如此才允许 `Option<bool>`：none、true、false 始终是三个值。
- `.model()` 也可以注册 `Option<T>`，但目前只有 select 的 `e-model` 接受 `Option<String>` model（见“Select”）；其他 `e-model` 和 `&mut` prop 使用 Option model 会报错。ECML 组件的 `define Props` 按同样的规则声明 `Option<T>` prop（见“组件”）。

## Rust 控件（x- 标签）

Rust 控件是 ECML 的兜底接口：任何 ECML 还没有适配的组件，或者应用自己的 egui 代码，都可以注册成一个控件，在模板里用 `x-` 前缀的标签绘制。

```rust
View::<State>::builder()
    // 叶子控件：返回绘制出的 Response
    .widget("chart", |w| w
        .prop::<f32>("max")
        .prop::<Option<String>>("title")
        .show(|ui, cx| {
            let max = cx.prop::<f32>("max");
            let title = cx.prop::<Option<String>>("title");
            my_chart(ui, &cx.state().points, max, title.as_deref())
        }))
    // 容器：声明 slot，由 Rust 决定 ECML 内容画在哪里
    .widget("panel", |w| w
        .slots(["default", "header"])
        .show(|ui, cx| {
            egui::Frame::group(ui.style())
                .show(ui, |ui| {
                    cx.slot("header", ui);
                    ui.separator();
                    cx.slot("default", ui);
                })
                .response
        }))
    // 修改状态：复制、编辑，再用 cx.update 提交
    .widget("volume", |w| w.show(|ui, cx| {
        let mut volume = cx.state().volume;
        let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0));
        if response.changed() {
            cx.update(move |s| s.volume = volume);
        }
        response
    }))
    // 行控件：cx.row() 是这一行的数据，cx.key() 是它的 key，与行的 .on() 相同
    .list("todos", read, find, key, |rows| rows
        .widget("avatar", |w| w.show(|ui, cx| avatar(ui, &cx.row().owner))))
```

```html
<tooltip text="Click to expand">
    <x-chart id="chart" :max="limit" title="Sales"
             @click="open_detail" @secondary_click="open_menu" />
</tooltip>

<x-panel :disabled="busy">
    <template #header><text>Settings</text></template>
    <switch e-model="dark" />
</x-panel>

<layout e-for="todo in todos" main_dir="left_to_right">
    <x-todo.avatar />
    <text>{{ todo.title }}</text>
</layout>
```

### 命名

- 标签写作 `x-<名字>`，名字是注册名（snake_case，如 `x-line_chart`）；行控件写作 `x-<别名>.<名字>`，与 `@click="todo.remove"` 相同。`x-` 是前缀，不属于名字。
- 内置标签不含 `-`；import 的名字目前允许 `-`，所以新增一条规则：以 `x-` 开头的 import 名字在加载时报错。这样 `x-` 前缀只属于 Rust 控件，不会与内置标签或组件重名。parser 需要允许标签名中出现 `.`（目前只有属性名允许）。
- 注册名在同一作用域（根、同一个列表的行或同一个包）内唯一，重复注册会在 `build` 时报错。

### Rust 注册

- `.widget(name, |w| w ... .show(f))`：`w` 是一个声明构建器，`.prop::<T>(name)`、`.model::<T>(name)`、`.handler::<H>(name)`、`.slots([...])` 声明接口，`.show(f)` 给出绘制函数，返回完成的声明。没有 props 或 slot 时直接写 `|w| w.show(f)`。
  - `.prop::<T>` 是值，对应 ECML 组件的 `T`。
  - `.model::<T>` 是可写路径，对应 ECML 组件的 `&mut T`；`T` 是 String、bool 或数字，不能是 `Option`。
  - `.handler::<H>` 是调用方的 handler：`H` 是 `fn()` 或 `Option<fn()>`，与 ECML 组件 `define Props` 的写法相同。标签必须传 `fn()`；`Option<fn()>` 可以不写或传 `none`；组件的 `Option<fn()>` prop 无论有没有传都可以直接传下去。

  有了 model 和 handler prop，控件不需要知道状态类型也能修改调用方的数据，包里的控件需要这一点（见“包”）。
- `f: Fn(&mut egui::Ui, &mut Cx<S>) -> egui::Response`。它是 `Fn` 而不是 `FnMut`，所以同一个控件可以嵌套在自己的 slot 里；需要内部可变状态时用 `Cell`/`RefCell`，或存在 egui memory 里。`Cx` 提供：
  - `state() -> &S`：读取状态。循环里的列表迭代器借用着状态，所以任何位置都只能读。
  - `update(impl FnOnce(&mut S) + 'static)`：修改状态。修改排在队列里，和事件 handler 一起在遍历结束后按树顺序、只在每帧第一个 pass 执行，因此多 pass 时不会重复执行。
  - `prop::<T>(name) -> T`：读取模板为值 prop 或 model prop 传入的值。`T` 必须与声明完全一致（按 `TypeId` 比较）；名字未声明或类型不符是 Rust 代码的错误，直接 panic 并写明声明的类型。
  - `set::<T>(name, value)`：写入 model prop，和 `e-model` 控件写它的 binding 一样：循环外立即写入，循环内缓冲到循环结束，并且只在每帧第一个 pass 写。
  - `call(name)`：运行 handler prop，和 `@click` 一样在遍历结束后按树顺序、只在每帧第一个 pass 执行。没有传的 `Option<fn()>` 什么也不做。
  - `has_handler(name) -> bool`：标签是否传了 handler；`fn()` 总是 true。控件可以据此省掉只有 handler 才需要的工作。
  - `slot(name, ui) -> egui::Response`：在 `ui` 中绘制调用方填入的内容；没有填写时什么都不画，返回一个空的 Response。
  - `has_slot(name) -> bool`：调用方是否填了这个 slot，控件可以据此省掉空 slot 周围的空间。组件把自己的 `<slot>` 转交给控件时，只有组件自己的调用方填了，才算填了；`e-if` 下的内容，只有按当前的值选中的分支画了东西时才算填了。名字未声明时和 `slot` 一样 panic。
  - `invalid() -> bool`：控件是 `<field validate="...">` 的控件，且该字段正在显示错误时为 true，相当于 `FormField::show` 传给闭包的 `invalid`；其他情况为 false。slot 里的控件不会继承它。
  - `id() -> egui::Id`：这个标签的 id，每帧相同，在 View 内唯一，`e-for` 里每行各不相同，用于控件自己保存的 egui 状态（拖动源、弹出层等）。它由元素的 ECML 身份派生，但和绘制控件所用 `Ui` 的 id 不同。
- 行控件的绘制函数收到 `RowCx<S, T, K>`，它可以当作 `Cx<S>` 使用，另外提供 `row() -> &T`（这一行的数据）和 `key() -> &K`（与行的 `.on()` 收到的 key 路径相同）。
- `state()` 返回的借用与 `slot()` 不能同时存在，由借用检查器保证。
- prop 的类型 `T` 是现有值类型之一、`egui::Color32`，或者它们的 `Option`（见“可选值与 none”）。`Color32` prop 与组件的 `Color32` prop 一样，接受 `$theme` 颜色路径、调用方的 `Color32` prop 和 `cond ? a : b`，绘制时得到 `ui` 所用主题里的颜色；Rust 绑定不能返回颜色，所以 `model` 不接受它。色阶和 variant 不能作为 prop，控件需要时通过 `egui_component::theme::current(ui)` 自己读取。`Option<bool>` prop 接受条件（作为 `Some(值)`）、`none`，或原样传入的 `Option<bool>` 名字。

### 模板属性

- 通用：`id`、`visible`/`:visible`，指令 `e-if`、`e-else-if`、`e-else`、`e-for`。
- `disabled`/`:disabled`：用 `ui.add_enabled_ui` 包住整个控件，slot 内容也随之禁用。
- 包裹它的 `<tooltip>` 把返回的 Response 交给 `Tooltip::new`（见“Tooltip”）。
- 事件：`@click`、`@double_click`、`@secondary_click`，分别对应返回的 Response 的 `clicked()`、`double_clicked()`、`secondary_clicked()`，名字跟随 egui。handler 无参数，可以是根或行 handler，与其他事件一样在遍历结束后按树顺序、只在每帧第一个 pass 执行。
- props：`name="..."` 是常量，`:name="..."` 是表达式，语法与类型检查同"动态样式"，可选 prop 可以写 `none`。必填 prop 未写、写了未声明的 prop，都在加载时报错。String prop 的常量支持 `{{ }}` 插值。model 和 handler prop 和 ECML 组件一样，总是写成 `:name="..."` 并传一个名字：可写的 binding、行 binding 或 `&mut` prop，或者 handler、行 handler 或 `fn()` prop。
- slot：规则与 ECML 组件相同。直接写的子元素填充 `default`，`<template #x>` 填充 `x`；只能填充声明过的 slot。没有声明 slot 的控件不能有子元素。
- `$contains_pointer.<id>`、`$contains_focus.<id>` 和 `View::response("<id>")` 使用返回的 Response。

### 运行时语义

- 绘制函数在元素所在位置直接拿到当前 `ui`，外面不包额外布局，大小由 egui 决定，所以父级 layout 的方向和间距照常作用于它。
- 身份：和其他元素一样，控件画在以其 ECML 身份（显式 id 或结构路径，循环中再加行 key）为 `scope_id` 的 Ui 里，所以同一个控件出现在多行时，控件内部存在 egui memory 里的状态互不干扰。
- 绘制函数在 egui 多 pass 时会执行多次，但它只能读状态；`cx.update` 只在第一个 pass 排队，所以仍然遵守"每帧最多提交一次"。修改在遍历结束后才生效，同一帧里排在后面的元素读到的仍是旧值，下一帧显示新值（有修改时会请求重绘）。
- slot 内容在调用方的 frame 中编译，使用调用方的名字、别名、id 和循环深度；其中的 `e-model` 写回和 handler 遵守 ECML 的常规约定。每个 slot 每帧最多绘制一次，以保证 id 唯一；重复绘制或绘制未声明的 slot 是 Rust 代码的错误，直接 panic。
- 热更新只替换模板树，注册的控件和其中的闭包保留。

## 包

包是发布在独立 crate 里的 ECML 组件，连同它们用到的 Rust 控件。应用可以把多个 crate 的包和自己的文件混在一起用，就像 React 和 Vue 应用混用 npm 包。包 crate 统一命名为 `egcpkg_<name>`（如 `egcpkg_dnd`），方便查找；本仓库的 `egcpkg_dnd` 是参考实现，`e2e/ecml_packages` 测试跨 crate 的包。

```rust
// 包 crate 里：.ecml 文件放在 ecml/ 下。
struct Dnd;

#[ecml::widgets(dir = "ecml", depends = other_package::package())] // 它的文件可以 import other_package/...
impl Dnd {
    #[widget(slots("default"), handlers(on_drop: fn()))]
    fn droppable(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>, // 不知道应用的状态类型
        #[model] _dropped: String,
        group: String,
    ) -> Response { /* ... */ }
}

pub fn package<S: 'static>() -> Package<S> {
    Dnd::package()
}

// 应用里。
View::<State>::builder()
    .package(egcpkg_dnd::package())
    .load(ecml::source!("ui/board.ecml"))
```

```html
import Draggable from "egcpkg_dnd/draggable.ecml"
```

- `#[ecml::widgets]` 标在一个只用来命名包的类型的 `impl` 上，为它加一个 `package()`：即 `ecml::package!(dir)` 加上块里的 `#[widget]` 函数、`depends = ...` 和 `enum_type = ...`，后两者就是 `Package` 自己的方法。函数写法与“派生注册”一节相同，只是 `Cx` 属于任意状态，写成 `Cx<impl Any>` 或 `fn name<S: 'static>(.., cx: &mut Cx<S>, ..)`。其他标注、行控件和 View 选项在包里没有意义，写了会报错。文件不在 crate 某个文件夹里的包，请用 `Package::inline` 或 `Package::dir` 手写。
- 解析：查找、版本选择和编译都由 Cargo 完成，`.package(...)` 再把包的文件交给 View，所以运行时从不搜索磁盘。不以 `./` 或 `../` 开头的 import 路径就是 `package/path`：第一段是包名，其余是包内路径。错误信息里包的文件显示为 `package/path`。
- 包名：取包 crate 的 `CARGO_CRATE_NAME`，也就是 `use` 时的写法（即使 crate 以 `egcpkg-dnd` 发布，包名也是 `egcpkg_dnd`）。
- 版本：包的次版本号与它所基于的 `egui_component` 一致，即 0.8.x 对应 0.8.x，这样看版本号就知道它适用于哪个 `egui_component` 和 egui。补丁号由包自己决定，可以随时发修复；破坏性变更等到下一个次版本再发。本仓库的包更进一步，版本始终与主 crate 完全相同。
- 作用域：包里的文件只能看到自己的 props、本包的控件、依赖包的文件和 `$theme`，看不到应用的 binding、handler、validator、list、enum 和控件，名字找不到时报错会说明这一点。数据由调用方通过 props 传入，校验函数也一样（`Validator` prop，所以包里的输入控件能参与应用的表单），所以包能用在任何应用里；包的控件对状态类型泛型，通过 model 和 handler prop 访问调用方。控件名按包隔离，两个包，或者包和应用，都可以各自注册 `x-droppable`。
- 可见性：应用的文件可以 import 应用注册的包；包的文件可以 import 包内自己的文件（相对路径不能越出包）和它 `.depends` 的包，就像 Rust 代码只能 `use` 声明过的依赖。
- 依赖随包一起注册。View 把它们展开，同名的只留一份：文件、控件名和依赖都相同就是同一个包，否则加载时报错，这通常说明 Cargo 编译了它的两个版本。同一个包注册两次也会报错。
- v1 不支持：包注册 binding、handler、validator 或 list（它们依赖状态类型），以及包组件使用 `Row<list>`、`List<list>` 类型的 prop（它们引用的是应用的 list）。泛型的行 prop 可以以后再加。

## Markdown

开启 `markdown` feature 时，`Builder::load_markdown(source)` 以 `.md` 文件代替 `.ecml` 文件作为根文件加载，`Builder::markdown_element(kind, source)` 则为它把一种 Markdown 元素（`markdown::ElementKind`）映射为 ECML 组件。约定写在 [Markdown 贡献指南](MARKDOWN_DESIGN.zh.md) 的第二层；简而言之：

```rust
View::<State>::builder()
    .bind("count", |s| s.count)
    .markdown_element(markdown::ElementKind::Heading, ecml::source!("docs/heading.ecml"))
    .load_markdown(ecml::source!("docs/page.md"))
```

- 文档是一个根文件：其中的 ECML 元素、预览和引入的组件使用 builder 上的名字，并共用一个 id 空间，所以文档中任意两个元素不能使用相同的 `id`。文档本身由 `markdown` 以 `MarkdownStyle::builder().build(ui)` 绘制。
- ECML 元素在 Markdown 解析文件之前被扫描出来。每个元素替换为行数相同的注释，因此 Markdown 的行号以及 ECML 的行号和列号都与文件一致，两者的错误都指向文件中的位置。
- 映射的组件像一个匿名包一样注册，以应用注册的包为依赖：它能看到自己的 prop、`$theme` 和自己 import 的东西（例如 `egui_component/markdown.ecml` 和 `Alert`），看不到应用的名字，它自己的 import 路径相对于它所在的位置。它的 prop 在 builder 加载时、任何文档使用之前就与元素的 prop 对照检查。实例在编译期按元素创建，计入实例数上限；内容作为一个内部节点传入默认 slot，该节点用一次独立的 Markdown 绘制来绘制那个块的子元素。
- 热更新覆盖 `.md` 文件、它的 import、它的 `file=` 文件和映射的组件；`View::replace` 替换 `.md` 的文本。
- 应用通过 View 读取文档，所以结果会随热更新变化：`View::markdown()` 是编译后根文件的 `Doc`（标题用于目录，front matter 用于标题），`View::clicked_link()` 是上一次 show 中 View 绘制的任意 Markdown（根文件、映射内容和 `<markdown>`）里被点击的链接，`View::scroll_to_heading` 向根文件的 id 发送 `markdown::scroll_to_heading`。`Builder::markdown_options` 会传给每一次 Markdown 绘制；设为 `open_urls: None` 时由应用自己处理链接路由。

### markdown 元素

`<markdown>` 用 `markdown` 的 `MarkdownStyle::builder().build(ui)` 绘制写在模板里的 Markdown：

```html
<markdown>{{ m.text }}</markdown>
<markdown>
  ## Shortcuts

  Press `Ctrl` + `S` to save {{ name }}.
</markdown>
```

- 内容是直到 `</markdown>` 的原始文本，所以 `<`、`&` 和注释都属于 Markdown。和 `indoc!` 一样，去掉所有非空行共同的缩进以及首尾的空行。
- `{{ }}` 会插值，插入的值按 Markdown 解析：`{{ m.text }}` 绘制消息的 Markdown，而不是它的源码。`\{{` 和 `e-pre` 的转义规则与文本相同。
- 没有插值的内容在模板加载时解析，错误（`<markdown>` 不显示文件，所以 `file=` 代码块会报错；或者格式不对的 front matter）指向模板中的位置。有插值的内容只在生成的文本变化时重新解析，无法解析时按纯文本显示。
- 里面的 HTML 不是 ECML，但 `markdown_element` 映射的元素和 `.md` 根文件中一样由对应组件绘制，内容无论是直接写的还是插值的都一样。builder 加载任何根文件时都会加载并检查这些映射。
- 内容要到绘制时才知道，所以每个 `<markdown>` 为每个映射的组件编译一个实例（计入实例数上限），并用它绘制所有这种元素：实例的 prop 读取正在绘制的元素，默认 slot 绘制该元素的内容。每个被绘制的元素按它的块获得自己的身份，用于其中的 egui 状态。

## 扩展 ECML

新增组件或属性时，明确名称、类型、默认值、支持的动态绑定/事件、作用域和身份影响。添加 schema 校验及到现有组件或原生布局操作的渲染映射。组件的样式字段加到 `src/ecml/style.rs` 中该组件的 schema 里，编译器、运行时和 `style_attributes` 共用这份 schema。提供有效用法测试及有意义的失败/行为回归测试。新语法在 Gallery 的 ECML 页面中配可编辑 demo 说明（模板放在 `examples/gallery/src/ecml_demos/templates/`，并补齐 en/zh/ja 文案）；约定变化时同步更新中英文设计指南。新语法先在本文设计，实现后语法说明迁到 Gallery，运行时约定与不变量保留在本文。只为完整应用场景新增 ECML 示例，命名为 `ecml_*`。

当前适配项为 layout、frame、template、slot、card、scroll_area、virtual_list、separator、text、button、badge、icon_button、icon、avatar、link、progress、segmented_control、select、navigation、slider、text_edit（单行和多行）、switch、checkbox、field、tooltip、form、dialog、drawer，以及 `e-for`、`e-if`、`e-else-if`、`e-else` 指令、引入的组件和 `x-` 标签的 Rust 控件。事件有 `@click`、上述 text_edit 事件、text 的点击事件，以及 Rust 控件的 `@click`、`@double_click`、`@secondary_click`；内置处理函数 `$close` 关闭 dialog 或 drawer，`$submit` 和 `$reset` 提交或重置表单。可选属性接受 `none` 和只读的 `Option` binding。其他事件、由 Rust 计算的样式值、其他 `$theme` 字段、嵌套状态路径、作用域 slot、递归组件、更多事件/类型/组件、derive 辅助、延迟 model 和浏览器热更新均属未来工作，不是已接受语法。derive 必须保持可选，并生成与显式注册相同的模型。

## 提交前验证

在仓库根目录运行：

```sh
cargo fmt --all --check
cargo test --features ecml --lib
cargo check --features ecml --example ecml_hello_world
cargo check --release --features ecml --example ecml_hello_world
cargo test --features ecml --example ecml_todo_app
cargo check --features ecml --lib --target wasm32-unknown-unknown
```

按需先安装 WASM target。UI 变更还应运行示例，确认默认窗口内控件可见，不能只验证 Response 存在。保留多 pass 输入/点击、焦点与光标、实例隔离、间距继承与作用域、无效模板恢复和空闲文件唤醒的回归覆盖。还需运行 `cargo test -p egui-component-gallery`，它会校验 Gallery 中每个 ECML demo。中英文设计文档同时更新；约定与实现细节放在本文，语法参考与 demo 放在 Gallery，应用接入放在用户指南。
