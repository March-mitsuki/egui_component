# 更新日志

在此记录 breaking changes 及对应的迁移方式。

## 0.8.0

### 不兼容变更

- 主题新增必填的 `shadow`，里面是 `popover`（弹层、菜单、tooltip 和 toast）和 `dialog`（对话框、抽屉和窗口）两套阴影，原来写死在组件里。没有它的 `theme.json` 无法加载；要保持原来的外观，在 `light` 和 `dark` 里各加上：

  ```json
  "shadow": {
      "popover": { "offset": [0, 4], "blur": 16, "spread": 0, "color": [0, 0, 0, 28] },
      "dialog": { "offset": [0, 8], "blur": 32, "spread": 0, "color": [0, 0, 0, 40] }
  }
  ```

- ECML 的 `size="heading"` 改为 `variant="heading"`，与 Rust 的 `TextStyleBuilder::variant` 一致；`label_style.size` 和导航的 `text.size` 同样改为 `label_style.variant` 和 `text.variant`。`size` 只接受 `xxs` 到 `xl`，并且现在可以和 `variant` 一起写。
- 保存主题字号的结构体 `theme::TextSize` 改名为 `theme::TextSizeTokens`，与 `ButtonTokens` 一致。`theme::TextSize` 现在是枚举，成员为 `Xxs` 到 `Xl`。
- `markdown::Options::selectable` 改为 `Option<bool>`，默认 `None`：把 `selectable: false` 写成 `selectable: Some(false)`。
- `Text`、只读的 `Code` 和 Markdown 没有设置 `selectable` 时，跟随 egui 的 `style.interaction.selectable_labels`，和 egui 自己的 `Label` 一样；以前总是可以选中。egui 默认开启它，所以只有关掉它的应用会看到变化；要恢复原样，调用 `.selectable(true)`，Markdown 则设置 `Some(true)`。

### 新增

- 新模块 `vector`，用于 SVG 路径动画：`Path` 读取 SVG 路径数据，可以截取、变换和沿着走（`trim`、`transform`、`point_at`）；`Morph` 把一条路径变成另一条；`VectorImage` 把 SVG 文件或嵌入的图标读成各个部分；`VectorCanvas` 负责绘制，支持 egui 画笔没有的凹图形填充、路径裁剪和渐变。见 Gallery 的“Path Animation”。
- `animation::clock` 记录动画播放的时间，可以播放一次、循环、走完当前这一圈或暂停，`set_clock` 用来重播。在画布里可以用 `p.clock`，不需要 id，而且循环动画滚出视口后应用可以休息。`Spring::at`、`animation::segment` 和 `animation::keyframes` 把时间或其他数字变成需要的值。
- `vello_cpu` 和 `usvg` 成为直接依赖。egui 0.38 和 `egui_extras` 原本就会编译它们。
- 库里可能比较耗时的部分，例如矢量画布、ECML 视图、Markdown、代码高亮和虚拟列表，现在和 egui 一样用 `profiling` crate 做了标记。应用启用它的某个后端（例如 `profiling/profile-with-puffin` 或 `profile-with-tracy`）后，就能和 egui 的标记一起看到；不启用时，这些标记不产生任何代码。egui 原本就依赖 `profiling`。
- ECML `<text>` 可以写 `font.size`：任意 `f32`，或 `$theme.text_size.*`；`label_style.` 和导航的 `text.` 下也一样。其他标签的 `font.size` 现在也接受 `$theme.text_size.*`。Rust 对应的是 `TextStyle::builder().size(TextSize::Sm)`。
- ECML 的 `<frame>` 和所有 `Frame` 字段（如 card 的 `frame.`）支持阴影：`shadow` 取 `$theme.shadow.popover`、`$theme.shadow.dialog` 或 `none`，`shadow.offset[0]`、`shadow.offset[1]`、`shadow.blur`、`shadow.spread` 和 `shadow.color` 设置单个字段。为此属性名的段后面可以带 `[数字]`。
- ECML 的 Rust 控件可以声明 `egui::Color32` 和 `Option<egui::Color32>` 类型的 prop，模板传入 `$theme` 颜色，控件读到当前主题下的颜色。
- Gallery 新增 `profiling` feature：用一个窗口显示每一帧的时间花在哪里，并在控制台输出同样的报告。见 CONTRIBUTING.zh.md 的“测量性能”。

### 变更

- Toast 现在只在移动、淡入淡出时和到期时请求重绘，不再是只要显示就一直重绘。如果 toast 的 `content` 里有会变化的东西，比如下载进度，请在变化时调用 `ctx.request_repaint()`，和其他 egui 界面一样；自己会动的内容（比如没有数值的 `Progress`）不用改。

### 修复

- 加载中的按钮或徽章滚出视口后，仍会让应用一直重绘。
- `animation::animate` 在距离很短时会跳过最后一小段，从 0 到 1 时约为 0.7%。现在距离小于 10 点时，它会更接近目标才停下；更长的距离和以前一样。
- 窗口较窄时，Gallery 的“查看 Markdown 原文”按钮会盖住较长的页面标题，而且这样的标题会把页面撑得比窗口还宽。现在标题会换行，按钮放在标题下面。

## 0.7.0

### Breaking changes

- 从 `egui_component` 0.7.0 开始，支持的 egui 版本为 0.38。如果项目直接依赖 `egui`、`eframe` 或 `egui_extras`，请将这些依赖同步升级至 0.38；其他 egui 库也要换成对应 egui 0.38 的版本，例如 `egui_plot` 0.39。`egui_component` 自身的 API 没有变化。
- egui 0.38 把 `spacing.item_spacing.y` 的默认值从 `3.0` 改为 `4.0`，它的更新日志没有提到这一点。因此上下排列的组件之间会多出 1 point，页面会略微变高；组件自身的大小不变。想要原来的间距，在启动时设置一次：`ctx.global_style_mut(|style| style.spacing.item_spacing.y = 3.0)`。

## 0.6.1

### 新增

- `#[derive(ecml::Bind)]` 和 `#[ecml::bind]`：就在类型旁边把它的字段和方法注册给 ECML 模板，覆盖 builder 的全部功能。字段标注 `#[model]`、`#[bind]`、`#[list]` 或 `#[key]`；`#[ecml::bind] impl` 块里的方法标注 `#[bind]`、`#[model(set = f)]`、`#[on]`、`#[validator]`、`#[list(find = f)]` 或 `#[widget]`；struct 标注 `#[view(package = ...)]`。之后 `ecml::View::<State>::derived()` 返回注册好这一切的 builder。在列表的行类型里，`self` 就是那一行；持有列表的类型用 `#[on("todos.remove")]` 为行提供 handler。builder 没有变化；见 ECML_DESIGN.zh.md 的“派生注册”。
- `#[ecml::widgets(dir = "ecml")]`：用一个 `impl` 块写出 ECML 包，其中标注 `#[widget]` 的函数就是包的 Rust 控件，参数就是 props。`Package` 没有变化；见 ECML_DESIGN.zh.md 的“包”。
- `animation::set`、`set_pos2`、`set_vec2` 和 `set_rect`：把动画中的值直接放到某处，之后的 `animate` 从那里开始移动。

### 变更

- 设置 `Slider::step`（以及 ECML `<slider>` 的 `step`）后，拖动和点击现在也只会落在整步上，不再只有方向键遵守步长；值在两步之间时，方向键会走到相邻的一步。步长从范围的起点算起，范围的终点始终可以选到。用代码设置的值不会被吸附。想要自由拖动、同时自定义方向键，就不要设置 `step`，并在添加滑块之前取走按键：`if ui.memory(|m| m.has_focus(ui.next_auto_id())) { ui.input_mut(|i| i.count_and_consume_key(..)) }`。

### 修复

- 组件层层嵌套的 ECML 模板不再栈溢出；此前在 Windows 的 debug 构建里可能发生，因为主线程只有 1 MB 栈。组件展开后元素最多嵌套 128 层，在任何线程的栈上都能加载，更深则加载报错。Web 的 debug 构建超过大约 70 层时可能需要更大的栈，见 ECML_DESIGN.zh.md。`ecml` feature 现在依赖 `stacker`，Web 除外。
- `Dialog` 和 `Drawer` 关闭按钮的图标比 `Window` 的小。现在三者都是小号按钮配主题里中号按钮的图标大小，默认是 `14.0`。想要原来的大小，把 `ModalHeaderStyle` 的 `close_button.icon_size` 设为 `12.0`。
- 帧率低、同一帧收到多次方向键时，`Slider` 只移动一次。现在每次按键都算数。

## 0.6.0

### 不兼容变更

所有组件都改成了 egui 风格的 builder。`render` 函数、`Style::new*` 预设和 `Options` 结构体全部删除，不保留兼容层；下表列出每一个改成了什么。规则在所有组件上一致：

- 组件是一个 builder，像 egui 自己的 `Button`、`Slider` 一样用 `ui.add(...)` 加入，返回普通的 `egui::Response`：`ui.add(Button::new("Save"))`。会修改值的组件以 `&mut` 接收它，如 `Checkbox::new(&mut checked, "Remember me")`。弹出类组件沿用 egui 的 `ComboBox`，容器沿用 `Frame` 和 `Window`：`Select::new(id, text).show(ui, |ui| ..)`、`Card::new().show(ui, |ui| ..)`。
- 主题放在 context 里。启动时调用一次 `egui_component::set_theme(ctx, ui_theme)`，主题变化时再调用；组件从那里读取，并按 `ui.visuals().dark_mode` 取 `theme.dark` 或 `theme.light`，所以切换明暗就是和任何 egui 应用一样调用 `ctx.set_theme(egui::Theme::Dark)`。不再有函数接收 `&Theme`。自定义样式时，`egui_component::theme::current(ui)` 返回该 `Ui` 使用的主题。
- 组件外观是一个以组件命名的纯数据结构体，`ButtonStyle`、`BadgeStyle` 等，字段公开。`XStyle::builder()` 接收旧预设名字里的那些选项，每项都有默认值，`.build(ui)` 再按主题解析：`ButtonStyle::builder().variant(ButtonVariant::Outline).color(colors.red).size(ButtonSize::Sm).build(ui)`。`.color(..)` 也接受 `Option<Color>`。用 `.style(...)` 整个传入；要改某个字段就直接赋值，或者用结构体更新语法：`ButtonStyle { palette, ..ButtonStyle::builder().build(ui) }`。`_xs`/`_md`/`_color` 预设族和逐字段的样式 builder 已删除。不调用 `.style(...)` 时使用 `XStyle::builder().build(ui)`。样式和 builder 都实现了 `Clone` 和 `Debug`，但不是 `Copy`：一个样式用在多个组件上时请传 `style.clone()`，存在变量里的 builder 要 build 两次也请先 clone。`ButtonPalette`、`ButtonMetrics`、`theme::Color` 这类小的值类型仍是 `Copy`；`theme::Color` 实现了 `Debug`。
- 布局和行为放在 builder 上（`.width`、`.icon_left`、`.hint_text`、`.loading`），外观放在 style 里。`ButtonState`、`Options::state` 和其他禁用开关已删除：用 `ui.add_enabled(false, ...)` 禁用组件，用 `.loading(true)` 标记加载中。
- 文本参数接收 `impl Into<String>`，图标接收 `impl Into<egui::ImageSource>`。字段和方法使用 egui 的命名：颜色为 `fill`、`hover_fill`、`active_fill`、`text_color` 和 `stroke`；边缘内的空白是 `inner_margin`（`egui::Margin`），0.5 里是 `padding_x: f32`；部件之间的间距是 `icon_spacing` 或 `item_spacing`，0.5 里是 `gap`；控件高度是 `min_height`，内容加上边距的上下两边更高时会变高；空输入框里的文字是 `hint_text`，多行输入框的行数是 `desired_rows`，与 egui 的 `TextEdit` 一致。字段改名列在表格下面。
- 尺寸和变体枚举（`ButtonSize`、`ButtonVariant`、`BadgeVariant`、`CheckboxSize`、`SwitchSize`、`SelectSize`、`TextEditSize`、`TextEditVariant`、`CardSize`、`AvatarSize`）位于 `egui_component::theme`。
- `match_button_palette`、`match_badge_palette` 和 `match_text_edit_palette` 已删除：`Color::to_button_palette(variant)` 和 `to_badge_palette(variant)` 给出某个色阶的配色，无颜色的配色由 `XStyle::builder().build(ui)` 给出。

| 组件 | 0.5 | 0.6 |
| --- | --- | --- |
| button | `button::render(ui, "Save", button::Style::new_solid_md(theme), Options::default())` | `ui.add(Button::new("Save"))`；样式 `ButtonStyle::builder().variant(..).color(..).size(..).build(ui)`，其中有 `palette: ButtonPalette` 和 `metrics: ButtonMetrics`； `.icon_left`, `.icon_right`, `.width`, `.content_align`, `.loading`, `.spinner_side`, `.aria_label` |
| icon_button | `icon_button::render(ui, icon, label, Style, Options)` | `ui.add(IconButton::new(icon, "Close"))`；`IconButtonStyle::builder().variant(..).color(..).size(..).build(ui)` |
| icon_menu_button | `icon_menu_button::render(...)` | `IconMenuButton::new(icons).show(ui)` 返回被点击的索引；项为 `IconWithTooltip::new(icon, tooltip)` |
| menu_button | `menu_button::render(...)` | `MenuButton::new(&button_response).show(\|ui\| ..)`，可挂在任意 response 上；`MenuStyle` 与其他菜单共用 |
| badge | `badge::render(ui, text, badge::Style::new_solid(theme), Options)` | `ui.add(Badge::new("New"))`；`BadgeStyle::builder().variant(BadgeVariant::Solid).build(ui)`；`.icon_left`, `.icon_right`, `.loading`, `.sense` |
| segmented_control | `segmented_control::render(ui, &mut v, &[(A, "A")], Style, Options)` | `ui.add(SegmentedControl::new(&mut v, [(A, "A"), (B, "B")]))`；`SegmentedControlStyle { selected, unselected: ButtonStyle, track_*, item_spacing, animation }` |
| checkbox | `checkbox::render(ui, &mut on, Style, options.label("Remember"))` | `ui.add(Checkbox::new(&mut on, "Remember"))`，或 `Checkbox::without_text(&mut on)` |
| switch | `switch::render(...)` | `ui.add(Switch::new(&mut on))`；`SwitchStyle { on_fill, off_fill, knob_color, .. }` |
| slider | `slider::render(...)` | `ui.add(Slider::new(&mut v, 0.0..=1.0).step(..))`；`SliderStyle { track_fill, fill, thumb_fill, thumb_stroke, width, .. }` |
| progress | `progress::render(...)` | `ui.add(Progress::new(Some(0.4)))`，`None` 为不确定进度; `ProgressStyle { track_fill, fill, .. }` |
| text | `text::render(ui, text, Style, Options)` | `ui.add(Text::new("Hi").style(TextStyle::builder().variant(TextVariant::Heading).build(ui)))`；`truncate` 是 `TextStyle` 的字段 |
| text_edit | `text_edit::render(ui, &mut s, Style, options.multiline(4))` | `ui.add(TextEdit::singleline(&mut s))` / `TextEdit::multiline(&mut s).desired_rows(4)`；`.hint_text`, `.password`；`TextEditStyle::builder().variant(..).color(..).size(..).build(ui)`，`max_rows` 在样式里 |
| select | `select::render(...)`, `select::render_item(...)` | `Select::new(id, selected_text).hint_text(..).show(ui, \|ui\| { ui.add(SelectItem::new("A", sel == A)) })`；选项沿用 select 的样式 |
| link | `link::render(ui, text, href, Style, Options)` | `ui.add(Link::new("Docs", href).open(Some(Target::NewTab)))`；`LinkStyle::builder().variant(LinkVariant::Subtle).build(ui)`；`.button(ButtonStyle)` 让链接显示为按钮；新增 `.icon_left` |
| icon | `icon::render(...)` | `ui.add(Icon::new(lucide::HEART))` |
| avatar | `avatar::render(...)` | `ui.add(Avatar::new("Ada Lovelace"))`；`AvatarStyle::builder().size(AvatarSize::Lg).build(ui)`，背景用 `fill` |
| separator / divider | `separator::render`, `divider::render` | `ui.add(Separator::new())`, `Divider::new().show(ui, \|ui\| ..)` |
| code | `code::render(ui, &mut code, lang, Style, Options)` | `ui.add(Code::new(&mut code, "rust").desired_rows(3))` |
| color_picker | `color_picker::render(...)` | `ui.add(ColorPicker::new(&mut color))` |
| calendar / date_picker | `calendar::render(...)`, `date_picker::render(...)` | `ui.add(Calendar::new(&mut selection, &mut month))`, `ui.add(DatePicker::new(&mut selection, &mut month))` |
| card | `card::render(ui, Style, \|ui\| ..)` | `Card::new().show(ui, \|ui\| ..)`；`CardStyle::builder().size(CardSize::Lg).build(ui)` |
| accordion | `accordion::render(...)` | `Accordion::new("Title").open(&mut open).show(ui, \|ui\| ..)`；id 取自标题 |
| field | `field::render(...)` | `Field::new("Email").show(ui, \|ui\| ..)` |
| tooltip | `tooltip::render(...)` | `Tooltip::new(&response).show(\|ui\| ..)`，可挂在任意 response 上 |
| navigation | `navigation::render(...)`, `navigation::group(...)` | `Navigation::new("Main").show(ui, \|ui\| ..)`，里面放 `ui.add(NavigationItem::new("Home").current(is_home))`；样式字段已改名（见 ECML） |
| scroll_area | `scroll_area::render(ui, Style, Options, \|ui\| ..)` | `ScrollArea::vertical()` / `horizontal()` / `both()` 加 `.id_salt`, `.max_height`, `.min_height`, `.auto_shrink`, `.scroll_offset`, `.stick_to_bottom`，然后 `.show(ui, \|ui\| ..)`；`ScrollAreaStyle::builder().framed(true).build(ui)` |
| virtual_list | `virtual_list::render(...)` | `VirtualList::new(id).show(ui, rows, key, \|ui, row\| ..)` |
| dialog / drawer | `dialog::render(...)`, `drawer::render(...)`, `modal::render_header` | `Dialog::new(id)` / `Drawer::new(id).side(..)` 加 `.open(&mut open)`, `.title`, `.header`, `.footer`, `.close_on_escape`, `.close_on_backdrop`, `.width`，然后 `.show(ctx, \|ui\| ..)` 返回 `Option<ModalResponse { inner, response, close_reason }>` |
| window | `window::render(...)` | `Window::new("Title").open(&mut open).show(ctx, \|ui\| ..)` |
| toast | `toast::info(ctx, msg)` 等、`toast::custom`, `toast::renderer(ui, theme)` | `Toast::new(ToastKind::Info, msg).duration(..).content(..).show(ctx)` 返回其 id；用 `toast::draw(ctx)` 绘制 |
| markdown | `markdown::render(ui, id, &doc, Style::new(theme), Options::default(), map)` | `Markdown::new(id, &doc).style(MarkdownStyle::builder().build(ui)).options(Options { .. }).map(\|ui, el, children\| ..).show(ui)` |

样式字段按 egui 的命名改名，Rust 和 ECML 样式属性一致：

| 结构体 | 0.5 | 0.6 |
| --- | --- | --- |
| `ButtonMetrics`、`BadgeStyle`、`SelectStyle`、`TextEditStyle`、`NavigationItemStyle` | `height`、`padding_x: f32` | `min_height`、`inner_margin: Margin` |
| `ButtonMetrics`、`BadgeStyle`、`SelectStyle`、`LinkStyle`、`CheckboxStyle` | `gap` | `icon_spacing` |
| `SegmentedControlStyle`、`ModalHeaderStyle`、`IconMenuButtonStyle`、`ComposerStyle`、`MessageStyle` | `gap` | `item_spacing` |
| `SegmentedControlStyle` | `track_padding: f32` | `track_inner_margin: Margin` |
| `CheckboxStyle` | `box_size`、`border_color: Color32` | `icon_width`、`stroke: Stroke` |
| `InputPalette` | `placeholder_color`、`border_stroke` | `hint_text_color`、`stroke` |
| `CalendarStyle` | `padding: i8`、`row_gap`、`month_gap`、`header_gap`、`border_stroke` | `inner_margin: Margin`、`row_spacing`、`month_spacing`、`header_spacing`、`stroke` |
| `ColorPickerStyle` | `border_stroke` | `stroke` |
| `MarkdownStyle` | `block_gap`、`item_gap`、`code_bg`、`code_block_padding: f32` | `block_spacing`、`item_spacing`、`code_fill`、`code_block_inner_margin: Margin` |
| `ComposerStyle`、`BubbleStyle` | `padding` | `inner_margin` |
| `ComposerStyle` | `placeholder_color` | `hint_text_color` |
| `MessageStyle` | `footer_gap` | `footer_spacing` |

类型为 `egui::Vec2` 的字段沿用 egui 自己的 `_padding` 命名（`code_padding`、`table_cell_padding`，与 egui 的 `button_padding` 一样）；`AccordionStyle::header_padding_y` 设置的是 egui 的 `button_padding.y`，也保留原名。`Divider::content_padding` 改为 `item_spacing`。弹层沿用 egui 的 `gap`（`TooltipStyle::gap`、`MenuStyle::gap`、`SelectStyle::popup_gap`）。

- ECML：`View::show(&mut self, ui, &mut state)` 不再接收主题，`Cx::theme()` 已删除；在 Rust 组件里调用 `egui_component::theme::current(ui)`。`Builder::markdown_options` 接收 `markdown::Options`。模板语法和标签不变，但样式属性改为跟随新的样式结构体：
  - `button`：`height`、`padding_x`、`text_size`、`icon_size`、`corner_radius` 和 `gap` 改为 `metrics.min_height`、`metrics.inner_margin`（可写 `.left`、`.right`、`.top`、`.bottom`）、`font.size`、`metrics.icon_size`、`metrics.corner_radius` 和 `metrics.icon_spacing`；颜色为 `palette.fill`、`palette.hover_fill`、`palette.active_fill`、`palette.text_color` 和 `palette.stroke`；`font_weight` 改为 `font.weight`，`content_align` 不变。
  - `badge` 和 `icon_button` 的颜色为 `palette.*`；`segmented_control` 的两种状态像按钮一样分别写成 `selected.*` 和 `unselected.*`。
  - 改名：`avatar` 的 `bg_color` → `fill`；`switch` 的 `on_bg`/`off_bg` → `on_fill`/`off_fill`；`progress` 和 `slider` 的 `track_color`/`fill_color`/`thumb_color` → `track_fill`/`fill`/`thumb_fill`；`checkbox` 的 `checked_bg` → `checked_fill`；`navigation` 的 `padding`/`radius`/`selected_background`/`hover_background`/`selected_hover_background`/`selected_color` → `inner_margin`/`corner_radius`/`selected_fill`/`hover_fill`/`selected_hover_fill`/`selected_text_color`；`select` 的选项样式由 `item_hover_fill` 和 `item_corner_radius` 设置。
  - 上表中的样式字段以新名字作为属性，比如 `select` 的 `inner_margin.left`、`checkbox` 的 `icon_width`。
  - 标签属性跟随 Rust builder：`select` 和 `text_edit` 的 `placeholder` → `hint_text`；`is_invalid` → `invalid`；`rows` → `desired_rows`；`input_type="password"` → 开关属性 `password`；`scroll_area` 的 `with_frame` → `framed`；`avatar` 的 `url` → `image`。
  - 使用旧属性名的模板加载时报 "unknown attribute"，并指出该属性。
- `egcpkg_dnd`：`draggable::render`、`droppable::render` 和 `sortable::render` 改为 `Draggable::new(id, payload).group(..).show(ui, ..)`、`Droppable::new().show(ui, ..)` 和 `Sortable::new(id).show(ui, ..)`，样式为 `DraggableStyle`、`DroppableStyle` 和 `SortableStyle::builder().framed(true).build(ui)`；返回值为 `DraggableResponse`、`DroppableResponse` 和 `SortableResponse`。`draggable::handle` 不变。
- `egcpkg_message_scroll`：`bubble`、`message`、`message_scroll` 和 `composer` 改为 `Bubble::new(id)`、`Message::new(id)`、`MessageScroll::new(id)` 和 `Composer::new(id, &mut text)`，各自带 `.style(..)` 和 `.show(ui, ..)`，样式为 `BubbleStyle`、`MessageStyle`、`MessageScrollStyle` 和 `ComposerStyle::builder().build(ui)`。`Composer::placeholder` 改为 `hint_text`。ECML 里 `<message_composer>` 的 `placeholder` prop 改为 `hint_text`，`<message_scroll>` 的 `padding_x` 和 `padding_y` 改为 `inner_margin_x` 和 `inner_margin_y`。
- `components::request` 和 `components::utils` 改为 crate 内部私有。
- 主题 JSON：`button` 下每种尺寸的 `size` 改为 `min_height`，`padding` 改为 `inner_margin`，并改成 margin 对象（旧的 `8.0` 写成 `{ "left": 8, "right": 8, "top": 0, "bottom": 0 }`），`gap` 改为 `icon_spacing`，与 `ButtonMetrics` 一致。Rust 的 `theme::ButtonStyle` 和 `ButtonStyles` 改为 `ButtonToken` 和 `ButtonTokens`，`AvatarStyle` 和 `AvatarStyles` 改为 `AvatarToken` 和 `AvatarTokens`，不再和组件的样式同名。旧格式的主题文件会加载失败；请在两种模式里改这三个键。
- `form`：`Form::show` 只接收内容闭包 `|form, ui| ..`，和 `egui::Frame::show` 一样，数据留在你自己的代码里，由闭包捕获。托管草稿（`show::<D>`、`remove::<D>` 和 `FormResponse::data`）、`show_with_data` 和 `show_with_state` 已删除；要自己保存状态，用 `.state(&mut form_state)` 传入。字段改为 builder：`form.field(ui, key, value, render, validate)` 改为 `form.field(key, value).validate(validate).show(ui, render)`，`field_with_error` 改为同一个 builder 上的 `.error_ui(..)`。默认的错误信息是主题红色的小字。`submit_button` 和 `reset_button` 已删除；在任意 `Button` 里调用 `form.request_submit()` 或 `form.request_reset()`。`Form::request_submit_id` 和 `request_reset_id` 改为 `Form::request_submit` 和 `Form::request_reset`。
- `font`：字体属于 `Context`，egui 的字体表就是唯一的字体目录。`FONT_MANAGER`、`FontManager`、`FamilyKey`、`DEFAULT_FONT_FAMILY_ALIAS` 和 `consts` 模块已删除，也不再需要每帧调用什么：`apply(ctx)` 已删除。迁移方法：
  - `FONT_MANAGER.load_from_bytes(family, data, index)` 改为 `font::add(ctx, family, FontFace::new(data).index(index))`；`replace_family` 改为 `font::set_family(ctx, family, [FontFace::new(..), ..])`，`remove_family` 改为 `font::remove(ctx, family)`。`remove_face` 已删除。
  - `FontManager::read_file(path)` 改为 `FontFace::from_path(path)`，`load_system_font_with_fallbacks(alias, families)` 改为 `font::set_family(ctx, alias, FontFace::system(families)?)`。`FontFace` 现在是 builder，有 `.index`、`.y_offset`、`.weight` 和 `.italic`，`new` 接受 `Vec<u8>`、`&'static [u8]` 或 `Blob`。
  - `set_fallback_chain(&[..])` 改为 `font::set_default(ctx, [..])`，按先后列出组件使用的所有字体；默认字体族不再是别名 `"NotoSans"`。不调用时，组件按加入顺序使用所有用 `font::add` 加入的字体族。名字也可以是应用自己放进 egui 字体表的字体的 key。
  - `set_y_offset_factor(family, factor)` 改为按字体设置的 `FontFace::y_offset(factor)`。
  - `get_egui_font_family(ctx, family, weight, italic)` 改为 `font::egui_family(ctx, Some(family), weight, italic)`，`default_egui_font_family(ctx)` 改为 `font::egui_family(ctx, None, FontWeight::Regular, false)`。
  - `with_base_fonts` 和 `set_base_fonts` 已删除：应用自己的字体用 `ctx.set_fonts` 或 `ctx.add_font` 放进去，在 `font::add` 之前或之后都可以。之后的 `ctx.set_fonts` 优先：用 `font::add` 加的字体如果不在新表里就没了。
  - `TextStyle` 和 `LinkStyle` 的字体放在 `font: font::Font` 里（见下文）；`TextStyle::builder().font_family("Inter")` 设置字体族，传字面量时不做堆分配。
  - egui 的 `Monospace` 不再被追加默认字体。Markdown 代码和 `code` 组件改用「egui 的 `Monospace` + 默认字体」绘制，所以仍能显示中日韩文字；要改 egui 自己的字体族，请调用 `font::set_egui_family`。
- 所有带文字的组件把文字字体放在同一个字段 `font: font::Font { family, size, weight }` 里，builder 都有 `.font_family("Inter")`。`Font::font_id(ctx)` 给出 egui 的 `FontId`。
  - `TextStyle` 和 `LinkStyle`：`size`、`font_family`、`font_weight` 改为 `font.size`、`font.family`、`font.weight`。
  - `ButtonStyle`：`metrics.text_size` 和 `font_weight` 改为 `font.size` 和 `font.weight`；`ButtonMetrics` 不再有 `text_size`。主题 JSON 的按钮 token 仍保留 `text_size`。
  - `BadgeStyle`：`text_size` 和 `font_weight` 改为 `font.size` 和 `font.weight`。`SelectStyle`、`TextEditStyle`、`CalendarStyle` 和 `ComposerStyle`：`text_size` 改为 `font.size`。
  - `AccordionStyle` 新增标题的 `font`，仍是 `Medium`；它的字体族也用于正文。`CalendarStyle::font` 用于星期和日期数字，这些原来用 egui 的 `Proportional` 绘制，现在改用默认字体。
  - ECML：`font_weight` 改为 `font.weight`，`font_family` 改为 `font.family`，`text.` 和 `label_style.` 下也一样；`text_size` 和 button 的 `metrics.text_size` 改为 `font.size`，`selected.font_weight` 改为 `selected.font.weight`。样式字段现在接受文字，所以所有带字体的标签都能设 `font.family`，比如 `<button font.family="Inter">` 或 `:font.family="family"`；`<link>` 也接受 `font.*`，`ecml::style_fields` 对它报告类型 `"text"`。

### 新功能

- `Link::icon_left` 在链接文字前放一个图标，与放在文字后的 `icon_right` 对应。
- gallery 的 API 参考列出每个组件的 builder 方法和样式结构体字段。
- gallery 的 Docs 新增 System 分类，包含字体、toast、表单和动画四个页面；Components 页面也在 System 下列出这四项，各有演示和指向详细页面的链接。Toast 从 Overlays 移到了这里。
- `font::set_egui_family(ctx, family, fonts)` 把每个字体的常规字重放到 egui 某个字体族（如 `Proportional`）的最前面，让 egui 原生控件也用这些字体；egui 的字体留在后面。`font::families(ctx)` 列出 `set_default` 能用的名字。

## 0.5.1

### 修复

- 在 Linux 和 FreeBSD 上，同时使用 egui_component 和 eframe 0.37 的应用可以正常编译了。eframe 会打开 fontconfig-sys 的 `dlopen` feature，导致 font-kit 直接调用的 fontconfig 函数不存在；现在 egui_component 在这些平台上也打开 font-kit 的 `source-fontconfig-dlopen`，fontconfig 改为运行时加载，编译时也不再需要它的开发包。

- 对读屏器来说，`dialog` 和 `drawer` 现在只是一个对话框。egui 给 `Modal` 的区域分配了对话框角色，组件又在里面另加了一个带名字的对话框，读屏器会先进入一个没有名字的对话框，再进入真正的那个。现在 modal 状态和名字（来自标题或 `aria_label`）都设在 egui 的节点上，里面那层只是普通容器。
- 弹出层现在只有一个节点，role 与内容相符。`date_picker` 不再出现两个没有名字的对话框，`select` 的选项是列表框（listbox）而不是菜单，`color_picker` 的编辑器是非 modal 对话框而不是菜单，色块上标有 `aria-haspopup="dialog"`。

### 仓库变更

- crate 现在会打包 `md_*` 示例和 `examples/shared/`，这些示例和 `ecml_md_mapping` 都会引用后者；0.5.0 的包里 `ecml_md_mapping` 无法编译。
- 更新了 `Cargo.lock`，替换掉被撤回（yanked）的版本。应用会自己解析依赖，不受影响。
- 新增 `.gitattributes`，在所有平台上都以 LF 检出文本文件，Windows 上检出的 Gallery 和测试因此可以正常运行。

## 0.5.0

### 不兼容变更

- `scroll_area::render` 现在返回 `egui::Response`（整个滚动区域的 response，包括外框），不再返回 `()`。它的 id 每帧相同，所以可以接收一次性请求：`scroll_area::scroll_to_bottom(ctx, response.id)` 在滚动区域下一次绘制时滚到底部。写成语句的调用不需要修改；当作 `()` 表达式使用的地方（比如 match 分支）需要在末尾加 `;`。
- `scroll_area::Options` 新增 `stick_to_bottom: bool`（默认 `false`）。完整的结构体字面量需要加上它，或写 `..Default::default()`。开启后，内容变高时滚动区域在同一帧内跟随底部，直到用户往上滚动；里面的 `virtual_list` 会保持底部在视口内，不做锚定。滚动区域自己设置的偏移（包括 `Options::scroll_offset`）现在也会停掉 egui 的惯性滚动；以前快速滑动之后，惯性会把视口从这个位置带走。
- `ecml::Value` 新增 `U64(u64)` 和 `Enum(&'static EnumInfo, usize)`，`ecml::ValueKind` 新增 `U64` 和 `Enum(&'static EnumInfo)`，两者现在都是 `#[non_exhaustive]`，以后再加值类型就不算破坏性变更。对它们的 `match` 需要加上 `_` 分支。
- `button::Style` 新增 `font_weight: FontWeight`（默认 `FontWeight::Medium`），`slider::Style` 新增 `thumb_stroke: egui::Stroke`，`segmented_control::Style` 新增 `track_fill`、`track_stroke`、`track_corner_radius`、`track_padding`、`gap` 和 `animation`，`navigation::Style` 新增 `selected_hover_background: Color32`（当前项在指针下时的背景）。写全字段的结构体字面量需要补上这些字段，或使用 `..Style::new(theme)`；穷尽解构模式需要列出它们或使用 `..`。
- `button::Options` 新增 `spinner_side: Side`（默认 `Side::Start`）。写全字段的结构体字面量需要补上它，或使用 `..Default::default()`；使用 `Options::default()` 和构造方法的代码不受影响。
- `segmented_control::render` 的选项参数从 `&[(T, &str)]` 改为 `choices: &[C]`，`C` 是任何 `Clone + Into<segmented_control::Choice>` 的类型。`(value, label)` 元组会转成纯文字的 `Choice`，所以传元组切片或数组的调用（如 `&[(Range::Day, "Day")]`）不用改；推断不出元素类型的调用（如传空的 `&[]`）需要写上类型标注。
- 只差一个参数或开关的变体都并进了 `Options`，每个组件只保留一个 `render`：
  - `code::render` 的 `code` 参数从 `&str` 改为 `&mut dyn egui::TextBuffer`，`code::Options` 加了生命周期参数，并新增 `rows` 和 `aria_label` 字段。和 egui 的 `TextEdit` 一样，由传入的文本决定能否编辑：传 `&mut code.as_str()` 或 `&mut "..."` 照旧只读显示，传 `&mut String` 就能编辑。完整写出字段的 `Options` 需要补上 `..Default::default()`。
  - 删除 `checkbox::render_with_label(ui, checked, label, style, options)`，改用 `checkbox::render(ui, checked, style, options.label(label))`。`checkbox::Options` 新增 `label: Option<&str>`。
  - 删除 `text_edit::render_multiline(ui, text, rows, style, options)`，改用 `text_edit::render(ui, text, style, options.multiline(rows))`。`text_edit::Options` 新增 `multiline: Option<usize>`。
  - 删除 `scroll_area::render_global(...)`，改用 `scroll_area::render(...)` 并设置 `options.global_style(true)`。`scroll_area::Options` 新增 `global_style: bool`。
- 删除 ECML 中 `button`、`icon_button` 和 Rust 控件（`x-` 标签）的 `tooltip` 属性，改用新的 `<tooltip>` 包裹元素（见“ECML 行为变更”）。`<button tooltip="Save">Save</button>` 改写为 `<tooltip text="Save"><button>Save</button></tooltip>`，`:tooltip="expr"` 改写为 `<tooltip :text="expr">`。仍使用旧属性的模板会在加载时报 "unknown attribute"。Rust 控件现在可以声明名为 `tooltip` 的 prop。
- `egui_component_router::Location` 新增 `hash: Option<String>`，即 URL 的片段。完整写出字段的结构体字面量需要补上它，或用 `..router.location()`；`Location::new` 不用改，创建时不带片段。

### 新功能

- 新增 `markdown` feature（包含在 `full` 中），提供 `markdown` 模块，用主题和现有组件绘制 Markdown 文档。`Doc::parse(source, ParseOptions)` 解析 CommonMark 以及 GitHub 的表格、任务列表、删除线和提示块（`> [!NOTE]` 等），可选的 `key: value` 形式的 front matter，以及代码取自 `ParseOptions::include` 的 ```` ```rust file=PATH ```` 代码块。`Doc::headings()` 列出所有标题及 GitHub 风格的 slug。`markdown::render(ui, id_salt, &doc, Style::new(theme), Options::default(), map)` 负责绘制；每个块级元素（`Element::Heading`、`CodeBlock`、`BlockQuote` 等）先交给 `map`，它返回是否已经画了这个元素，类似 MDX 的 `components`；`Children::show` 绘制元素包含的内容。链接在悬停时显示手型光标（可选中的文字里也一样），点击会写入 `Response::clicked_link`；`Options::open_anchors` 让 `#slug` 链接滚动到对应标题（与 `markdown::scroll_to_heading` 相同），`Options::open_urls`（`Option<link::Target>`，默认 `Some(Target::SameTab)`）打开其他链接，设为 `None` 时交给应用处理。链接的颜色和下划线来自 `Style::link`（一个 `link::Style`）；比文档宽的代码块和表格在本库的 `scroll_area` 中横向滚动，样式来自 `Style::scroll_area`。详见 [MARKDOWN_DESIGN.zh.md](MARKDOWN_DESIGN.zh.md)。

- 新增 `link` 组件：`link::render(ui, text, href, style, options)` 绘制点击后打开 `href` 的文字，屏幕阅读器将其读作链接，带手型光标和焦点环。`link::Options::open` 接受 `Some(Target::SameTab)`（默认）、`Some(Target::NewTab)`（相当于 HTML 的 `target="_blank"`），或 `None`：不打开，由应用自己处理点击；按住修饰键点击时总是在新标签页打开。两种目标只在 Web 上有区别，原生应用都在系统浏览器中打开。`link::Style::new(theme)` 是带下划线的蓝色链接，`new_subtle(theme)` 是悬停才显示下划线的弱化链接，`link::Style::button(button::Style)` 让链接使用任意按钮外观；`underline` 取 `Underline::Always`、`Hover` 或 `Never`，`icon_right` 在文字后加图标。
- `button::Style::font_weight` 设置按钮文字的字重，对应 builder `.font_weight(...)`。
- `slider::Style::thumb_stroke` 是滑块圆点外圈的描边；ECML 模板中用 `thumb_stroke` 设置。
- `segmented_control` 的选项画在一条底槽上，选中项的背景会滑动到用户点选的位置。`Style::new_color(theme, color)` 指定指示块的色阶；底槽由 `track_fill`、`track_stroke`、`track_corner_radius`、`track_padding` 和 `gap` 控制，每项都有同名 builder 和同名 ECML 样式。`animation: Option<Spring>`（默认 `Some(Spring::SNAPPY)`；`None` 表示立即移动）设置滑动方式，有同名 builder；弹簧冲过头时指示块也不会超出底槽。选项文字只在指示块已经滑到的部分变成选中颜色，所以文字会随着指示块滑过而变色；屏幕阅读器会立即读到新的选中项。
- `FontManager::set_y_offset_factor(family, factor)` 把某个字体族的字形下移字号的 `factor` 倍（负数为上移），在任何用到它的地方生效，不改变行高和布局。egui 按整行的行框居中，所以像 Noto Sans CJK 这样字母上方留白远多于下方的字体，在图标旁边会显得偏低；约 `-0.07` 能让 Noto Sans CJK 的大写字母居中。设为 `0.0` 取消偏移。
- 新增 `animation` 模块（不需要 feature），提供弹簧动画。`Spring { stiffness, damping, mass }` 描述运动方式，预设有 `Spring::SMOOTH`（不回弹）、`SNAPPY`（轻微回弹，默认值）和 `BOUNCY`；`Spring::new(duration, bounce)` 和 SwiftUI、Motion 一样，用以秒为单位的稳定时长和 -1 到 1 的回弹程度来设置。`animation::animate(ctx, id, target, spring)` 返回这一帧的值，并把位置和速度保存在 egui 的内存里，用法类似 `Context::animate_value_with_time`：第一次调用时直接停在目标上，中途目标改变时保留当前速度，静止之前会持续请求重绘。`animate_pos2`、`animate_vec2` 和 `animate_rect` 对点、向量和矩形做同样的事。`SpringState { value, velocity }` 及其 `step(spring, target, dt)`、`is_at_rest(target)` 用于把同样的运动保存在自己的状态里。运动按解析解精确计算，在任何帧率下都一样。静止的值开始运动时按一帧的时长起步，所以应用空闲一段时间后再改目标，也会有动画，而不是直接跳到终点。Toast 的滑入和重新堆叠改用它，参数保持不变（刚度 200、阻尼 22）。
- 新增 `badge` 组件：`badge::render(ui, text, style, options)` 绘制一个小巧的圆角标签，用于状态或版本号等，读屏器把它读作文字。`badge::Style::new(theme, color, BadgeVariant, icon_left, icon_right)` 接受 `BadgeVariant::Solid`、`Surface` 或 `Outline` 和可选的色阶，配色与同变体的按钮一致；`new_solid`、`new_surface`、`new_outline` 及其 `_color` 版本是预设。Badge 只有一个尺寸：高 20 点，文字 12 点、中等字重，圆角为全圆；每个 `Style` 字段（`height`、`padding_x`、`text_size`、`font_weight`、`icon_size`、`gap`、`corner_radius`、`palette`、`icon_left`、`icon_right`）都有同名构造方法可以修改。`badge::Options` 有 `loading`（显示转圈，并向读屏器标记为忙碌）、`spinner_side`、`sense`（默认 `Sense::hover()`；`Sense::click()` 让它成为按钮）和 `aria_label`。
- `components::Side`（`Start`，默认；或 `End`）表示放在按钮或 badge 的哪一端。`button::Options::spinner_side` 设为 `Side::End` 时，加载中按钮的转圈放在文字后面，构造方法为 `.spinner_side(...)`。
- `code::render(ui, &mut code, language, style, options)` 传入 `&mut String` 时就地编辑代码，高亮与只读显示一致，内容改变时重新高亮，使用同一个 `code::Style`。它没有边框和背景，外观随外层容器；代码行不自动换行；Tab 键插入制表符。`code::Options` 设置 `rows`（代码行数不足时显示的行数，默认 1）和 `aria_label`。它是一个文本框，不是编辑器：没有行号、补全和缩进规则。和 `code::render` 一样需要 `code` feature。
- `segmented_control::Choice` 描述分段控件的一个选项：`Choice::new(value, label)` 显示标签文字，`.icon(icon)` 在文字前加图标，`Choice::icon_only(value, icon, label)` 是只显示图标的正方形，读屏器按 label 朗读。三种可以放在同一组里，例如 `segmented_control::render(ui, &mut tab, &[Choice::new(Tab::Home, "Home").icon(lucide::HOUSE), Choice::icon_only(Tab::Grid, lucide::LAYOUT_GRID, "Grid view")], style, options)`。图标和文字一样，在指示条覆盖的地方变成选中文字颜色。
- `theme_gen::color_scale(seed, &theme, dark)` 用一个种子色生成色阶，和 `theme_gen::generate` 用 `Options::seed` 生成 `primary` 的方式相同：每一级取种子色的色相和彩度，配上亮色或暗色模式下该级的亮度，并调整 `l5` 到 `l7` 和 `foreground`，使它们与 `theme` 的背景色达到 4.5:1 对比度。把结果赋给任意色阶（比如 `theme.colors.red`），就能在那里使用自己的颜色。
- `egui_component_router` 会保留 URL 的片段，也就是 `#` 后面的部分。`Router::hash()` 读取它（已解码，不含 `#`）；`Router::set_hash(Some(slug), HistoryMode::Push)` 在当前路由和查询参数上设置片段，效果和点到某一节的链接一样，传 `None` 则去掉。`Router::set_location(location, mode)` 推入或替换完整的位置，`Location::with_hash` 给位置设置片段。浏览器历史会连同片段一起恢复；在 Web 上，启动时以及用户在地址栏改片段时都会读取它。`navigate` 和 `replace` 会清掉片段，和清掉查询参数一样。
- `ecml::tag_attributes(tag)` 列出内置 ECML 标签接受的属性（不含 `id`、`visible`、指令和 `Style` 字段），有 `:` 写法的同时列出；不是内置标签时返回 `None`。`ecml::style_fields(tag)` 按 `ecml::style_attributes` 的顺序列出标签的 `Style` 字段属性，并给出每个字段的取值种类（`"length"`、`"u8"`、`"i8"`、`"color"`、`"align"` 或 `"font_weight"`）。编译器用同一份列表检查属性，所以基于它们做的工具和文档会和编译器保持一致。

### 外观变更

以下变更只影响组件的默认外观，应用自己设置的 `Style` 字段或主题 token 仍然优先。整体上，亮色和暗色模式的默认样式都向 shadcn/ui 的 “nova” 风格靠拢：中性灰、细边框、圆角，只有浮层才有柔和的阴影。

- `examples/theme.json` 的主题 token：`corner_radius.lg` 改为 10（原先 12），`xl` 改为 14（原先 16）。`theme_gen::generate` 也按同样比例缩放圆角 token：`lg` 为 `Options::radius` 的 1.25 倍（原先 1.5 倍），`xl` 为 1.75 倍（原先 2 倍），所以圆角设为 8 时生成的主题和 `examples/theme.json` 的圆角相同。按钮 `xs` 到 `lg` 的高度为 24、28、32、36 点（原先 18、24、32、40），图标更小（10、12、14、16 点；原先 10、14、20、26），内边距也更小。自定义主题保留原值；如需一致，复制 `button` 和 `corner_radius` 两段。
- 按钮和图标按钮的圆角：`xs`、`sm` 用 `corner_radius.md`，`md`、`lg` 用 `lg`，文字改为中等字重。不带颜色时，outline 按钮为背景色填充加 `gray.l2` 边框，ghost 按钮悬停时为 `gray.l1`、按下时为 `gray.l2`，`Surface` 按钮为灰底（`gray.l1`，与 avatar 占位圆的灰色相同）、无边框，悬停时为 `gray.l2`，按下时为 `gray.l3`。不带颜色的 `Surface` badge 也用 `gray.l1` 填充。原先不带颜色的 `Surface` 按钮是 70% 不透明度的深色底配背景色文字。
- `progress` 高 4 点（原先 6），底槽为 `gray.l1`。`slider` 轨道保持 4 点，颜色改为 `gray.l1`，并和 `progress` 一样铺满整个宽度；圆点为背景色加 1.5 点 primary 色外圈，悬停时有柔和光晕。
- `segmented_control` 的选项放在 `gray.l0` 底槽上，选中项是会滑动的 primary 色块；见新功能。
- `text_edit` 和 `select` 的 `xs` 到 `lg` 高度为 24、28、32、36 点，透明填充、`gray.l2` 边框，占位文字为弱化色。`select` 的菜单改为浮层样式：背景色填充、`gray.l1` 细边框、`corner_radius.lg` 和柔和阴影，选项悬停时为 `gray.l0`，勾选标记用文字颜色。
- `switch` 为 32 × 18 点（`md`；`sm` 24 × 14，`lg` 40 × 22），关闭时为灰色。复选框边框为 `gray.l4`。
- `card` 为 `gray.l1` 细边框、无阴影，`sm`、`md`、`lg` 的内边距为 12、16、24 点。`dialog` 和 `drawer` 的阴影更大更柔和，内边距 16 点，遮罩更浅；`dialog` 的底部操作区上方多留 8 点，`drawer` 不再有边框。`window` 标题栏为 `gray.l0`，圆角为 `corner_radius.lg`，并带有和 `dialog` 相同的阴影。
- `tooltip`、`menu_button`、`icon_menu_button` 和 `color_picker` 的菜单与 `select` 使用同一种浮层框。Toast 为 `corner_radius.lg`、细边框、浮层阴影和 16 点图标。
- `accordion` 标题改为中等字重并加高，`avatar` 为 `gray.l1` 底配 `fg.subtle` 文字，`navigation` 项高 32 点，当前项背景为 `gray.l1`、指针悬停时为 `gray.l2`，其他项悬停时为 `gray.l0`（原先两者都是叠一层 5% 不透明度的前景色），分别与 surface 按钮的底色和悬停色、outline 按钮的悬停色相同，`field` 标签改为中等字重。
- `calendar` 用前景色表示选中，用 `gray.l1` 表示区间，今天用 `gray.l2` 描边标出。
- Markdown 表格改为圆角外框（`Style::table_corner_radius`）、灰底表头（`table_header_fill`）及其下方的分隔线，行之间用细线（`table_row_stroke`）分隔，并和 GitHub 一样给每隔一行的正文行加浅色底（`table_stripe_fill`，`bg.subtle`）。线条和底色贯穿整个表格，表格会填满给它的宽度：文字用不完的空间按各列宽度的比例分给各列；比这更宽的表格仍像原来一样横向滚动。原先表格只有文字那么宽。单元格留白由 `table_cell_padding` 控制（默认左右 12 点、上下 8 点）。`table_stroke` 改为 `gray.l2`（原先是 `gray.l3`）。
- Markdown 的行内代码和正文一样在行内垂直居中，不再贴着行底；只有行内代码的一行与普通文字行等高。原先只放代码的表格单元格更矮，显得比旁边的单元格偏高。
- 代码（包括 Markdown 行内代码和 `code` 组件）中等宽字体缺少的字符，会回退到 `FontManager` 的字体：先用应用的 `FontFamily::Monospace` 字体（顺序不变），再用默认字体族和回退链的常规字重。原先使用 egui 默认字体时，代码里的中日韩文字会显示为缺字方框。
- `scroll_area` 的滚动条浮在内容上，不再在旁边占一列，内容可以一直排到右边缘。滚动条宽 6 点，悬停时不变宽，没有轨道，只在指针位于区域内时显示，比如用滚轮或触控板滚动时。嵌套在里面的原生 `egui::ScrollArea` 和多行 `text_edit` 也使用同样的滚动条。
- `drawer` 和 `dialog` 的内容区，以及 `select` 的菜单，改用本库的 `scroll_area` 滚动，滚动条和其他滚动区域一致；原先用的是 egui 自带的 `ScrollArea`，滚动条取应用的样式。
- `select` 的高度、内边距、字号、间距和箭头大小改为取主题的 `button` 尺寸，和同尺寸的按钮完全对齐；`lg` 字号为 14 点（原先 15），箭头为 10 到 16 点（原先所有尺寸都是 12）。箭头按 Lucide 的 `chevron-down` 绘制：宽为图标框的一半、高为四分之一，端点圆头，线宽为框的 1/12。
- Markdown 行内代码改为圆角背景，和 GitHub 一样两侧留出一点空隙：圆角由 `Style::code_corner_radius` 控制（默认 `corner_radius.sm`），留白由 `Style::code_padding` 控制（默认左右 4 点、上下 1 点，`x` 同时也是两侧空出的距离）。换行的代码每行各有一块背景。原先的背景是紧贴文字的直角方块。
- 加载中按钮的转圈替换所在一侧的图标，所以那一侧有图标的按钮开始加载时宽度不变。原先转圈画在左侧图标之外，按钮会加宽一个转圈的位置。

### 修复

- `switch` 放在半像素位置时（在更高的行里居中就可能这样，比如 ECML 的 `<layout cross_align="center">`），圆点会比轨道中线高半个像素，看上去圆点上方的空隙比下方窄。绘制时轨道会对齐到整像素，圆点不会；现在 switch 先把自己的矩形对齐到整像素，两者用同一个矩形。
- ECML 中 `cross_align="center"` 或 `"max"` 的横向 `<layout>` 现在会让每个子元素都以最高的那个子元素为准对齐。egui 逐个放置一行里的子元素，每个只按这一行目前的高度对齐，所以排在较高输入框前面的复选框会停在靠上的位置，而不是对齐到输入框的中线或底部。现在单行的行一开始就取上一遍里最高子元素的高度，高度变化时会在显示前重画这一帧。带 `main_wrap`、`height` 或 `max_height` 的行仍按原来的方式放置。
- 在绘制 toast 的应用里，点击 `field` 的标签现在能让文本输入框获得焦点。`toast::renderer` 判断焦点是否在 toast 内的方式会让 egui 在同一帧交出标签刚给出的焦点；`virtual_list` 判断焦点所在行时也有同样的问题。
- `segmented_control` 放在从右到左排列的行末（例如页头右侧）时，比旁边的按钮低 3 点；现在与它们对齐。
- `segmented_control` 整体移动时（比如容器知道尺寸后把它居中、窗口改变大小或横向滚动），指示块会跟着一起移动，只有选中新选项时才滑动。原先它按屏幕坐标做动画，会落在后面，从控件上一帧所在的位置滑过来，途中被挤在轨道开头。

### ECML 行为变更

- 不以 `./` 或 `../` 开头的 import 路径原先会报错，现在指向已注册的包里的文件，例如 `import Draggable from "egcpkg_dnd/draggable.ecml"`。包是发布在独立 crate 里的 ECML 组件和 Rust 控件：在包的 crate 里用 `ecml::package!("dir")` 构建，用 `Builder::package` 注册。包里的文件只能看到自己的 props、本包的控件、它 `.depends` 的包和 `$theme`，看不到应用注册的名字。包 crate 统一命名为 `egcpkg_<name>`，详见 ECML 指南的“Use component packages”。
- 256 KiB 的上限改为按单个文件计算，不再按文件及其引入的全部文件合计。一个模板最多引入 256 个文件（包括包里的文件）的上限不变。
- Rust 控件可以声明可写 prop 和 handler prop，对应 ECML 组件的 `&mut T`、`fn()` 和 `Option<fn()>`：`.model::<T>(name)` 用 `Cx::set` 写入，`.handler::<fn()>(name)` 或 `.handler::<Option<fn()>>(name)` 用 `Cx::call` 运行，模板都写成 `:name="..."`。`Option<fn()>` handler 可以不写或传 `none`，这时 `Cx::call` 什么也不做，`Cx::has_handler` 可以判断有没有传。`Cx::has_slot` 判断模板有没有填某个 slot；组件转交给控件的 `<slot>`，只有组件自己的调用方填了才算；`e-if` 下的内容，只有按当前的值选中的分支画了东西时才算。这样控件不需要知道状态类型，也能修改调用方的数据。用错误的类型读取 prop 仍会 panic，提示语改为该 prop “is used as” 这个类型。
- `define Props` 里的 `Validator` 和 `Option<T>` 原先会报错，现在是 prop 类型。`Validator` prop 用 `:rule="name"` 接收调用方的校验函数（注册的或行的），组件里写在 `<field validate="rule">` 上，所以输入组件（包括包里的）能参与调用方的表单。`Option<T>` prop（`T` 为 `String`、`bool`、数字类型、`icon`、`fn()` 或 `Validator`）可以不写或传 `none`，只能用在可选属性能用的地方：没有传的 `Option<fn()>` 用在事件上时不绑定 handler，没有传的 `Option<Validator>` 让字段不做校验，所以可以在表单外使用。
- 条件中可以使用比较（原先会报错）：`==`、`!=`、`<`、`<=`、`>` 和 `>=`，例如 `e-if="kind == 'warning'"` 或 `:disabled="count >= 10"`。两边类型必须相同，和 Rust 一样不做转换；字面量取另一边的类型。`Option` 可以和 `none` 或某个值比较（这个值被当作 `Some(值)`），但没有顺序：`limit < 3` 会报错，并建议写成 `limit.unwrap_or(0) < 3`。`name.unwrap_or(value)` 即 Rust 的 `Option::unwrap_or`（默认值是字面量），在该类型能用的地方给 `Option` 一个值：插值、`:` 属性、prop 和比较。它是唯一的方法，其他调用都会报错。条件和 `cond ? a : b` 中引号里的文本现在可以包含 `||`、`&&` 和 `?`。
- `Option<bool>` 原先不能作为 prop 类型，现在可以：none、true、false 始终是三个值。它本身不是条件（`e-if="task"` 会报错，并建议写 `task == true` 或 `task.unwrap_or(false)`），调用方可以传条件、`none` 或 `Option<bool>` 名字，只写名字表示 `Some(true)`。Rust 控件的 `Option<bool>` prop 现在也接受 `:name="none"` 和 `Option<bool>` binding。
- Rust 控件新增 `Cx::id()`：这个标签的 id，跨帧不变，在 View 内唯一，`e-for` 里每行各不相同。控件自己保存的 egui 状态（比如拖动源）请用它，不要用 prop 的值来生成 id，因为两个标签可能传入相同的值。
- `<scroll_area>` 接受 `stick_to_bottom`（原先是未知属性），映射 `Options::stick_to_bottom`。它的 `View::response` 每帧保持同一个 id，所以 Rust 代码（比如按钮的 handler）可以用 `scroll_area::scroll_to_bottom` 让它滚到底部。
- `<avatar>` 原先是未知标签，现在是元素，对应 Rust 的 `avatar` 组件：必填的 `name` 是读屏器读出的名称，`url` 加载完成之前（或没有 `url` 时）显示它的首字母；`size`（`sm`、`md`、`lg`）；Style 字段 `bg_color` 和 `text_color`；`@click` 处理点击，同时让它成为按钮。
- `<link>` 原先是未知标签，现在是元素，即 Rust 的 `link` 组件：内容是链接文字，必填 `href`；`open`（`same_tab`、`new_tab`、`none`，默认 `same_tab`）；`variant`（`text`、`subtle`，或按钮的 `solid`、`surface`、`outline`、`ghost`，默认 `text`）；按钮外观时生效的 `size`；`color`（主题色阶）；`icon_right`；`aria_label`（没有文字时必填）；以及 `@click`，它和打开链接同时执行。
- `<virtual_list>` 原先是未知标签，现在是元素：只绘制它里面的 `e-for` 循环（直接放置，或经过 `template`、`slot`、`e-if`）中位于外层滚动区域视口附近的行。放在其他元素里的循环会全部绘制。行高可以各不相同：每行绘制时测量，测量前按估算值。`overscan` 和 `estimated_height` 是 `f32`；`anchor`（默认 `true`）在 `<scroll_area>` 里、视口上方的行高度变化时保持视口内容不动。对应的 Rust 组件是新增的 `components::virtual_list`，在 `scroll_area::render` 里传入列表、key 闭包和行闭包使用。锚定需要本库的 `scroll_area`；在 `egui::ScrollArea` 里列表仍然虚拟化，但不做锚定。
- 开启 `markdown` feature 时，`Builder::load_markdown(source)` 把 `.md` 文件作为 View 的根文件加载，文件中可以写 ECML。位于行首的元素是 ECML，在原位置用 builder 上的 binding 和 handler 绘制；front matter 中的 `import` 行引入组件，路径相对于 `.md` 文件；```` ```ecml preview ```` 代码块显示代码并在下方绘制它；`file=` 代码块相对于该文件读取。错误指向 `.md` 文件中的行和列，原生 debug 构建在保存时重新加载该文件、它的 import 和 `file=` 文件。`ecml::source!` 为此也接受 `.md` 文件。详见 [MARKDOWN_DESIGN.zh.md](MARKDOWN_DESIGN.zh.md) 的第二层。
- `Builder::markdown_element(kind, source)` 为 builder 加载的文档以及模板中的 `<markdown>` 元素，把一种 Markdown 元素映射为 ECML 组件，类似 MDX 的 `MDXProvider`。种类用新增的 `markdown::ElementKind` 表示（`Heading`、`Paragraph`、`CodeBlock`、`BlockQuote`、`Image`、`Rule`、`Table`、`List`、`Item`；由 `Element::kind()` 得到），一个映射涵盖所有级别的标题和两种列表。组件以 prop 的形式接收元素的字段，类型与 `markdown::Element` 相同（标题的 `level: u8`、`slug`、`text`，列表的 `ordered: bool`、`start: u64`，列表项的 `task: Option<bool>`，块引用的 `kind: Option<Alert>` 等），可以用 `import type { Heading } from "egui_component/markdown.ecml"` 和 `define Props { ..Heading }` 从内置类型文件展开；声明了默认 slot 时还会在其中接收元素的内容。它与包里的文件一样，只能看到自己的 prop、`$theme` 和自己 import 的东西；声明了元素不传的 prop 或类型不符时报错，并指出 prop 所在的文件。
- 所有会插值的地方，紧挨在 `{{` 前的反斜杠现在会像 Handlebars 一样转义它：`\{{` 显示 `{{`，`\\{{ x }}` 显示一个反斜杠后接 `x`。以前反斜杠是普通文本，`{{` 总是插值，所以在插值前紧挨着写反斜杠的文本现在需要写两个。其他位置的反斜杠不受影响。
- `e-pre` 以前是未知属性，现在是一个指令，和 Vue 的 `v-pre` 一样：写在有文本内容的元素（`text`、`button`、`link`、`checkbox`、`choice`、`markdown`）上时，内容按原样显示，不插值也不处理转义。
- 开启 `markdown` feature 时，`<markdown>` 以前是未知标签，现在是用 `markdown` 的 `Style::new(theme)` 绘制 Markdown 的元素：`<markdown>{{ m.text }}</markdown>` 绘制一个值里的 Markdown，也可以直接在标签里写 Markdown。内容是直到 `</markdown>` 的原始文本，所以 `<`、`&` 和注释都属于 Markdown，各行共同的缩进会去掉。没有插值的内容在模板加载时解析，错误指向模板中的位置；有插值的内容在文本变化时重新解析，无法解析时按纯文本显示。里面的 HTML 不是 ECML，`markdown_element` 映射的元素和 `.md` 根文件中一样由对应组件绘制。
- `u64` 以前是未知类型，现在和 `i64` 一样是值类型：binding、行 binding、`define Props`（`n: u64 = 3`）、`Option<u64>`、Rust 控件的 prop、插值、比较和 `unwrap_or` 都接受它。它的字面量不能为负，所以在需要 `u64` 的地方写 `-1` 会在加载时报错。没有内置属性接受它。
- 模板可以使用 Rust enum。`#[derive(ecml::Enum)]` 为变体不带字段的 enum 实现新的 `ecml::Enum` trait，`Builder::enum_type::<T>()` 注册它（包用 `Package::enum_type` 注册自己的 enum：包里的文件看得到，应用也可以直接 bind 它们而不必再注册）。之后 enum 就是一种值类型：binding、model、行 binding、Rust 控件的 prop 和 model、`define Props`（`side: Side = Side::Left`、`Option<Side>`、`&mut Side`）以及 `Option<T>` 都接受它。模板按 Rust 的写法写变体，如 `status == Status::Published`，并把变体作为 prop 传递：`side="Side::Left"` 或 `:side="name"`。enum 只支持 `==` 和 `!=`，并且永远不会显示为文本。不存在的变体、enum 和其他类型比较，以及 binding、list 或控件用到既不是应用注册、也不是包导出的 enum，都会在加载时报错。以前 `Type::Variant` 和 enum 类型的 prop 都会报错。详见设计文档的“类型：enum 与类型文件”。
- 没有根元素的文件以前会报错，现在是类型文件：只能写注释、`import type` 行和 `define type Name { ... }` 块，每个块是一组具名的 props，写法和 `define Props` 相同。其他文件用 `import type { Name } from "./types.ecml"`（或 `"<包名>/path.ecml"`）引入这些类型，用 `import type { Tone } from "<包名>"` 引入包的 enum，两者都可以用 `as` 改名，并用 `define Props { ..Name, extra: bool }` 把类型展开到自己的 props 里。类型在定义它的文件里解析，所以展开得到的 prop 用到的 enum，只要文件不写出它的名字就不需要 import。`import type { Alert } from "egui_component"` 引入 Markdown 的提示类型 `markdown::Alert`，它在开启 `ecml` feature 时 derive `ecml::Enum`。`define enum` 会报错并提示改用 Rust enum；在组件文件里写 `define type`、把类型文件当组件 import、用 `import type` 引入组件文件，也都会报错。包不能再命名为 `egui_component`。
- 开启 `markdown` feature 时，`View` 可以取到它绘制的 Markdown：`View::markdown()` 返回用 `load_markdown` 加载的根文件的文档，取的是最近一次编译的结果，所以会随热重载和 `replace` 更新（`headings()` 可用于目录，`front_matter_value("title")` 可用于页面标题）；ECML 根文件返回 `None`。`View::clicked_link()` 返回上一次 show 中被点击的链接目标（原样），范围包括根文件、映射元素的内容和 `<markdown>` 元素。`View::scroll_to_heading(ctx, slug)` 把根文件滚动到某个标题，与 `markdown::scroll_to_heading` 相同。`Builder::markdown_options(markdown::Options)` 设置这些 Markdown 的行为，以前固定为 `Options::default()`：设为 `open_urls(None)` 时链接不会打开任何东西，由应用根据 `clicked_link` 自行处理，例如指向应用内其他页面的相对链接。
- `ecml::sources!("folder")` 相当于对文件夹中每个 `.ecml` 和 `.md` 文件调用 `ecml::source!`，适合文档站点中各语言的页面：`sources.get("en/getting-started.md")` 返回该文件的 `Source`，不存在时返回 `None`；`sources.paths()` 列出所有这些文件。native debug 构建在取用时从文件夹读取，保存后热重载；release 和 Web 构建会嵌入每个这样的文件，以及它 import 或用 `file=` 展示的文件，每个文件只嵌入一次。
- `<badge>` 原先是未知标签，现在是元素，对应 Rust 的 `badge` 组件：文字内容是标签文字；`variant`（`solid`、`surface`、`outline`，默认 `solid`）；`color`，一个色阶；`:icon_left` 和 `:icon_right`，与 button 相同；`loading`；`spinner_side`（`start`、`end`）；`aria_label`，只有图标时必填；`@click`，与 `<avatar>` 一样让徽章变成 Tab 能到达的按钮，点击时执行处理函数；以及 Style 字段 `height`、`padding_x`、`text_size`、`icon_size`、`gap`、`corner_radius` 和 `palette.*`（`fill`、`text_color`、`stroke`）。
- `<button>` 接受 `spinner_side`（`start` 或 `end`），原先是未知属性，对应 `button::Options::spinner_side`。不写时转圈仍在开头。
- `<segmented_control>` 里的 `<choice>` 接受 `:icon`（用 `.bind` 注册的图标，或 `cond ? a : b`）和 `aria_label`，两者原先都是未知属性。图标画在文字前面。有图标但没有文字的选项只显示图标，是一个正方形，必须写 `aria_label` 供读屏器朗读；某一帧图标为 `none` 时，它把这个标签当作文字显示。有文字的选项不接受 `aria_label`，`<select>` 里的 `<choice>` 两者都不接受。
- `<segmented_control>` 接受 `color`（指示块的色阶，如 `$theme.colors.red`，默认 primary）和 `animation`（指示块滑动的方式：`smooth`、`snappy`（默认）、`bouncy` 或 `none`）。两者原先都是未知属性，也都可以加冒号写表达式。
- `<tooltip>` 原先是未知标签，现在是元素：`<tooltip text="Delete"><icon_button ... /></tooltip>` 绘制它包裹的那一个元素，元素被悬停或获得键盘焦点时用 Rust `tooltip` 组件显示 `text`。任何元素都能包裹，不只是按钮；被包裹的元素保留自己的 id、事件和读屏名称。`text` 支持插值，`:text` 可以是 `none` 或值为 `None` 的 binding，表示没有提示。它取代了 `tooltip` 属性（见“不兼容变更”）。
- `<navigation>` 和 `<nav_item>` 原先是未知标签，现在是元素，对应 Rust 的 `navigation` 组件：`<navigation e-model="page" aria_label="Docs">` 是一个 `navigation::group`，名称是必填的 `aria_label`；里面每个 `<nav_item value="intro">Introduction</nav_item>` 是一行 `navigation::render`，value 等于 `String` model 的那一项是当前项，点击其他项会写入它的 value。`current_kind`（`page`、`location`、`step`）映射到 `Options::current_kind`。导航项遵循 `<choice>` 的规则（`:value`、`e-for`、`e-if`、`<template>` 分组、重复值检查），并且必须有文字。Style 字段是 `height`、`padding`、`radius`、`selected_background`、`hover_background`、`selected_hover_background` 和 `selected_color`，`text.size`、`text.font_weight`、`text.color` 和 `text.font_family` 设置导航项文字。
- `font_weight` 成为 `<button>` 和 `<badge>` 的样式字段，因此 `<segmented_control>` 也有 `selected.font_weight` 和 `unselected.font_weight`。取值和 `<text>` 的 `font_weight` 一样，如 `medium`、`bold`，原先是未知属性。

### 仓库变更

- Gallery 已重写：页面是 `examples/gallery/content/{en,zh,ja}/` 下带可运行 demo 的 Markdown，原生和 Web 用同一个应用，包含 Docs、Components、ECML 和 Theme Generator。旧版 Gallery 已删除，新版接替它放在 `examples/gallery`，工作区包名为 `egui-component-gallery`。`cargo run --example gallery` 不再可用，改用 `cargo run -p egui-component-gallery`；在仓库根目录运行 `trunk serve` 不变。crate 不再打包 Gallery 源码。
- Gallery 仍在推送 `main` 上的 tag 时部署到 GitHub Pages，站点现在还会附带每个页面的 Markdown 和列出它们的 `llms.txt`。

## 0.4.0

### 不兼容变更

- 从 `egui_component` 0.4.0 开始，支持的 egui 版本为 0.37。如果项目直接依赖 `egui`、`eframe` 或 `egui_extras`，请将这些依赖同步升级至 0.37。
- `scroll_area::Style` 的构造函数按其他组件的规则重新命名：`Style::new(theme)` 现在是没有外框和内边距的普通滚动区域（原来的 `Style::new_no_frame()`），带外框的版本改为 `Style::new_with_frame(theme)`（原来的 `Style::new(theme)`）。原有的 `Style::new(theme)` 调用仍能编译，但会失去外框，所以请先把它们改为 `new_with_frame`，再把 `Style::new_no_frame()` 替换为 `Style::new(theme)`。两者的外框、内边距和尺寸都与以前相同。
- 表单和滚动区的 ID 参数现在要求 `egui::AsIdSalt`，`drawer::render` 的 ID 参数现在要求 `Hash + Debug`。如果自定义 ID 类型原先只实现了 `Hash`，请添加 `#[derive(Debug)]` 或手动实现 `Debug`。
- 各组件的 `Style` 现在只包含外观：颜色、尺寸、间距、字体、frame 和对齐。行为、状态、内容和无障碍名称移到 `Options` 结构体中，`render` 在 `style` 之后接收它（`select::render` 中位于末尾的 `menu_render` 闭包之前）。`Options` 实现了 `Default` 并提供构建方法，其中的字符串为借用的 `&str`。传 `Default::default()` 即可保持原来的默认值；`.disabled(true)` 等构建方法需从 style 移到 options，例如 `button::render(ui, "Save", style, button::Options::default().state(ButtonState::Loading))`。逐项列出字段的结构体字面量和穷尽解构需去掉被移走的字段。各组件移走的字段：
  - `text`：`selectable` 和 `sense`。用 `.selectable(false).sense(egui::Sense::click())` 让文字可点击，并从返回的 `Response` 读取 `clicked()` 或 `double_clicked()`；不加 `.selectable(false)` 时，双击还会选中一个词。
  - `code`：`selectable`。
  - `button`：`state`，以及新增的 `aria_label`。
  - `switch`：`disabled`，以及新增的 `aria_label`。
  - `text_edit`（`render` 和 `render_multiline`）：`placeholder` 和 `input_type`，以及新增的 `disabled`、`read_only`、`password_toggle_aria_label`（默认 `"Show password"`）和 `aria_label`。
  - `select`：`placeholder`、`disabled`、`is_invalid` 和 `popup_close_behavior`，以及新增的 `aria_label`；签名为 `render(ui, id, selected_text, style, options, menu_render)`。
  - `slider`：`disabled` 和 `step`，以及新增的 `aria_label`。
  - `segmented_control`：`disabled`。
  - `accordion`：`default_open` 和 `disabled`，以及原来的 `description` 参数，改为 `Options::description`：`render(ui, id, title, open, body, style, options)`。
  - `avatar` 和 `icon`：`sense`（`icon` 的移入已有的 `icon::Options`）。
  - `navigation`：新增的 `current_kind`。
  - `scroll_area`（`render` 和 `render_global`）：`scroll_offset`。
  - `window`：`init_pos` 和 `collapsible`，移入新增的 `window::Options`。
  - `color_picker`：`alpha` 和 `disabled`，移入已有的 `color_picker::Options`。
  - `icon_menu_button`：`menu.close_behavior`（改为 `close_behavior`），以及新增的 `menu_handle_aria_label`（默认 `"More options"`）。
  - `menu_button` 和 `tooltip`：`close_behavior`；签名为 `menu_button::render(ui, id, button_render, menu_render, style, options)` 和 `tooltip::render(target, content, &style, options)`。

  `aria_label` 选项为控件提供屏幕阅读器读出的名称，相当于 `aria-label`，会替代可见文字：例如在多个 Delete 按钮之一上设置 `.aria_label("删除 买牛奶")`，或为没有文字的 switch、没有可见标签的 slider 和输入框命名。`text_edit` 的 placeholder 不能代替名称，因为输入内容后它就不再显示。`checkbox`、`drawer`、`calendar` 和 `date_picker` 是本版本新增的组件，同样遵循这种划分。
- `color_picker::Style` 将 `size: f32` 拆分为 `width: f32` 和 `height: f32`。要保持正方形，请将两者都设为原来的尺寸。逐项列出字段的结构体字面量还需补上 `border_stroke` 和 `corner_radius`。可用 `Style::new(theme).width(...).height(...)` 保留默认边框和圆角，也可通过同名构建方法覆盖。色块默认仍为 32 × 32，透明度棋盘格在圆角轮廓内保持方格。
- `icon_button::Style` 的公开字段 `size: f32` 拆分为 `width: f32` 和 `height: f32`。直接读取 `style.size` 的代码应改为读取所需的宽度或高度。使用结构体字面量时，应将 `size` 替换为这两个字段。`.size(value)` 仍可同时设置宽高，`.width(value)` 和 `.height(value)` 可分别设置宽度和高度。
- `button::Style` 新增公开字段 `content_align: egui::Align`。逐项列出字段的结构体字面量需补上 `content_align: egui::Align::Center` 以保持居中。穷尽解构时需列出该字段或使用 `..`。构造函数默认使用 `Center`。可通过 `.content_align(...)` 选择 `Min`、`Center` 或 `Max`，将整组内容左对齐、居中或右对齐。
- `accordion`、`avatar`、`button`、`icon`、`icon_button`、`navigation`、`select`、`slider`、`switch` 的 `Style` 新增公开字段 `focus_ring: theme::FocusRing`（`slider::Style` 由原来的 `focus_color: Color32` 替换而来）。逐项列出字段的结构体字面量需补上 `focus_ring: theme.focus_ring`，与构造函数的默认值一致。穷尽解构时需列出 `focus_ring` 或使用 `..`。
- 主题 JSON 的 `light` 和 `dark` 现在都必须包含 `focus_ring` 对象，含 `color` 和 `width`。所有组件的键盘焦点指示器都由它绘制，`text_edit` 聚焦时的边框也使用它的宽度。在每个模式中加入例如 `"focus_ring": { "color": <颜色>, "width": 2.0 }`，颜色也可以用 `theme_gen::auto_focus_color(&theme)` 计算。颜色与背景的对比度应不低于 3:1。`theme_gen::generate` 默认由生成的 primary 推导颜色（设置了 `Options::focus_ring_color` 时使用该值），宽度取自 `Options::focus_ring_width`。
- `theme_gen::Options` 新增 `focus_ring_color_light: Option<Color32>`、`focus_ring_color_dark: Option<Color32>`（默认 `None`，按模式分别自动推导）和 `focus_ring_width: f32`（默认 `2.0`，两个模式共用）。逐项列出字段的结构体字面量需补上这些字段，或使用 `..Default::default()`。`theme_gen::apply_focus_ring(theme, color, width)` 用于设置单个模式的焦点环。
- `theme::Color.foreground` 由 `Option<Color32>` 改为必填的 `Color32`。主题 JSON 在两个模式下的每个色阶（`primary`、`gray`、`red`、`green`、`blue`、`yellow`、`orange`）都必须提供 `foreground`。以前缺省时，实心按钮文字回退到 `colors.fg.base`，开关圆钮回退到白色；如需保持原外观，可设为 `fg.base`，或像 gallery 主题现在这样，在 `fg.base` 和 `bg.base` 中选与 `l5`–`l7` 对比度更高的一个。`theme_gen::generate` 已为每个色阶生成该值。Rust 代码中把 `Some(color)` 改为 `color`，并去掉 `unwrap_or(...)`。
- `Color::to_button_palette` 不再接收 `&Theme`，改为 `color.to_button_palette(variant)`。
- 移除仅在 debug 构建中可用的 `UiTheme::dummy`。请用 `theme_gen::generate` 或已有的主题文件创建主题。
- `accordion::Style` 新增公开字段 `show_body_guide: bool`。逐项列出字段的结构体字面量需补上 `show_body_guide: false`。穷尽解构时需列出该字段或使用 `..`。正文竖线默认关闭，可通过 `.show_body_guide(true)` 开启。
- `accordion::Style` 将 `padding: i8` 拆为 `header_padding_y: i8` 和 `body_indent: i8`，分别控制标题上下各自的内边距，以及开启竖线时的正文左缩进。两者默认均为 `12`，负值按 `0` 处理。逐项列出字段的结构体字面量和穷尽解构需用这两个字段替换 `padding`。折叠组件的标题现在接受可转换为 `egui::WidgetText` 的值。可传入 `egui::RichText` 自定义标题样式，显式设置的标题颜色也会用于悬停下划线。标题栏默认透明、无描边，悬停时标题文字显示下划线。自定义 `hover_background` 时，透明值现在会沿用 `background`。
- `egui_component` 不再启用 `egui_extras` 的 `all_loaders` feature，只启用内置图标所需的 `svg`。需要加载其他图片的应用，例如 `avatar` 通过 `http(s)://` 或 `file://` 加载的头像，以及 PNG/JPEG、GIF、WebP，请在自己的 `egui_extras` 依赖中启用对应的加载器，例如 `egui_extras = { version = "0.37", features = ["all_loaders"] }`，并继续调用 `egui_extras::install_image_loaders(ctx)`。未启用时，`avatar` 会回退为显示名字首字母。
- `card::render` 现在与 `egui::Frame::show` 一样返回 `egui::InnerResponse<R>`：包含闭包的返回值，以及整个卡片（含 frame）的 Response。`renderer` 的类型从 `impl FnOnce(&mut Ui)` 改为 `impl FnOnce(&mut Ui) -> R`。以语句形式调用（`card::render(...);`）的代码无需修改；若调用被当作 `()` 表达式使用，例如 match 分支，或必须返回 `()` 的闭包的最后一个表达式，请在末尾加 `;`。读取 `.response.rect` 可获得卡片尺寸，`.inner` 为闭包返回的值。
- `field::render` 的 `input_content` 闭包现在必须返回输入控件的 `egui::Response`，返回值也从 `InnerResponse<R>` 改为 `InnerResponse<Response>`。点击 label 会聚焦该控件，`switch` 等开关类控件还会同时切换。大多数情况下，只需去掉闭包末尾的 `;`，把控件的 Response 返回即可；`form.field` 和 `form.field_with_error` 本身已返回该值。如需从闭包中带出其他数据，请赋值给闭包外声明的变量。field 的 label 不再可选中文本，也不会成为 Tab 停留点。
- `icon_button::render` 新增无障碍名称参数：`render(ui, icon, aria_label, style)`。屏幕阅读器会读出 `aria_label`（相当于 `aria-label`），它不会被绘制。请传入简短、已本地化的操作名称，例如 `"关闭"`。在整个 crate 中，`label` 指显示在界面上的文字，`aria_label` 指只给屏幕阅读器读的名称。
- `icon::render` 新增参数 `options: icon::Options`：`render(ui, icon, style, options)`。装饰性图标传 `Default::default()`。设置 `Options::aria_label` 可以为图标命名：可交互的图标（例如用 `icon::Options::default().sense(egui::Sense::drag())` 做拖拽把手）会作为按钮，只能悬停的图标会作为图片。可交互但没有设置名称的图标，在 debug 构建下会记录一次警告。
- 删除 `calendar::render_with_options`、`date_picker::render_with_options` 和 `color_picker::render_with_options`，`render` 改为把原来的 `options` 作为最后一个参数。把 `render_with_options` 调用改名为 `render`，原有的 `render` 调用末尾补上 `Default::default()`。
- `window::render` 末尾新增参数 `options: window::Options`。传 `Default::default()` 即可；设置 `close_aria_label` 和 `collapse_aria_label` 可以本地化关闭按钮和折叠按钮的屏幕阅读器名称，默认值为 `"Close"` 和 `"Collapse"`。
- `dialog::render` 改为和 `drawer::render` 相同的用法：`render(ctx, id, open, renderer, style, options) -> DialogResponse<R>`。请每帧传入你的 `open` 状态调用它，而不是只在打开时调用；`open` 为 false 时它什么也不画。`id`（`Hash + Debug`）用于标识模态框，必须稳定且唯一，取代被删除的 `Options::title`。关闭请求不会修改 `open`：读取 `response.close_reason()`（或 `should_close()`）后自己设置 `open = false`，保持打开即可否决这次关闭。新增的 `CloseReason` 区分关闭按钮、Escape、点击遮罩和内容调用 `ui.close()` 四种来源，新增的 `Options::close_on_escape` 和 `close_on_backdrop`（默认 `true`）可以关掉前两种。`dialog::Options` 因新增的 `aria_label` 而带上生命周期参数，见无障碍部分。renderer 改为接收和 `drawer` 共用的 `modal::Slots`，在上面注册 `header`、`body` 和 `footer`，三者都可省略；renderer 可以返回值，从 `response.inner` 读取。只有 body 会滚动：dialog 随内容长高，最高到屏幕高度（设置了 `Style::size.1` 时取该值），header 和 footer 始终可见。把 `if open { dialog::render(ctx, |ui| { ... }, style, Options::default().title("x")); }` 改为 `let r = dialog::render(ctx, "x", open, |slots| slots.body(|ui| { ... }), style, Default::default()); if r.should_close() { open = false; }`，再把 `render_header` 移到 `slots.header` 里，操作按钮移到 `slots.footer` 里。
- `dialog::render_header` 移到 `drawer` 共用的 `modal::render_header`，末尾新增参数 `options: modal::HeaderOptions`：`render_header(ui, theme, title, options) -> bool`。删除 `on_close` 闭包：关闭按钮通过 `close_reason()` 报告为 `CloseReason::CloseButton`，所以请在 `render` 之后一处处理所有关闭方式；返回值表示本帧是否点击了关闭按钮。options 传 `Default::default()` 即可，设置 `close_aria_label` 可以本地化关闭按钮的屏幕阅读器名称，默认值为 `"Close"`。`dialog::HeaderOptions` 移到 `modal::HeaderOptions`。
- `toast::custom` 在 `content` 前新增参数 `announcement: Option<&str>`：`custom(ctx, kind, duration, announcement, content)`。内容自己绘制了文字时传 `None`，屏幕阅读器会读出这些文字；内容没有文字（例如只有进度条）时，传 `Some("...")` 作为 toast 的播报名称。
- `progress::render` 在末尾新增参数 `options: progress::Options`：`render(ui, value, style, options)`。传 `Default::default()` 即可；如需让屏幕阅读器读出进度条的名称，设置 `Options::aria_label`，例如 `progress::Options::default().aria_label("上传")`，名称会和百分比一起读出。
- `navigation::render` 的第三个参数由 `selected` 改名为 `current`，类型和含义不变。
- 移除 `FontManager::set_egui_fonts`，请改用它原本转发到的 `FontManager::apply`。`get_egui_font_family_with_style` 合并进 `get_egui_font_family`，后者新增最后一个参数 `italic: bool`：现有调用补上 `false`，`get_egui_font_family_with_style` 的调用改名为 `get_egui_font_family`。
- `FontManager::load_from_bytes` 和 `replace_family` 改为接收 egui 的共享字节类型 `Blob`（在 `font::manager::Blob` 重新导出），不再接收 `&[u8]`。管理器因此不再把每个字体复制两份，同一个字体合集里的多个字形也共用一份字节。请用 `Arc` 包装字节：`load_from_bytes("ui", Arc::new(bytes), 0)`、`Arc::new(include_bytes!("font.ttf"))`、`replace_family("ui", &[(Arc::new(regular), 0)])`；要登记 `.ttc`/`.otc` 里的多个字形时，克隆同一个 `Blob` 即可。`FontFace::data` 也改为 `Blob`。
- `FontManager::load_from_file(family, path)` 由 `FontManager::read_file(path) -> Blob` 取代：先读一次文件，再用 `load_from_bytes(family, data.clone(), index)` 登记其中的字形。旧函数只能加载第 0 个字形。
- `FontFace` 新增公开字段 `weights: Option<(FontWeight, FontWeight)>`。带 `wght` 轴的可变字体现在会绘制轴上的每个字重：可变字体中的 Bold 文字会变粗，不再一律显示字体的默认字重。这类字形仍占用它自己声明的字重槽位（Noto Sans CJK VF 声明为 Thin），`remove_face` 按这个槽位删除。逐项列出字段的结构体字面量请补上 `weights: None`。
- `text::Style` 新增公开字段 `underline: egui::Stroke` 和 `strikethrough: egui::Stroke`，名称与 egui `TextFormat` 的字段一致。逐项列出字段的结构体字面量需补上 `underline: egui::Stroke::NONE` 和 `strikethrough: egui::Stroke::NONE` 以保持无装饰线。穷尽解构时需列出这两个字段或使用 `..`。构造函数默认两者均为 `Stroke::NONE`；用 `.underline(Stroke::new(1.0, color))` 或 `.strikethrough(...)` 绘制线条，宽度和颜色各自独立。
- `theme::TextEditPalette` 改名为 `theme::InputPalette`，并同时承载 `select` 触发器的颜色，两个输入类控件共用一套配色。新增 `hover_stroke`（悬停时的边框）和 `invalid_stroke`（`select::Options` 或本版本新增该选项的 `text_edit::Options` 中 `is_invalid` 为 true 时的边框）。`select::Style` 的颜色字段改为 `palette: InputPalette`：`normal_bg`、`hover_bg`、`text_color`、`placeholder_color` 和 `border_stroke` 在 palette 内保持原名；`active_bg` 和 `active_border_stroke` 改为 `focus_bg` 和 `focus_stroke`（弹层打开视为聚焦）；`hover_border_stroke` 改为 `hover_stroke`；`invalid_border_stroke` 改为 `invalid_stroke`。删除 `disabled_bg`、`disabled_text_color`、`disabled_border_stroke`、`invalid_hover_border_stroke` 和 `invalid_active_border_stroke`：禁用的 select 现在像禁用的 `text_edit` 一样按 egui 的禁用透明度变淡；无效状态的 select 悬停时边框颜色不变，打开时使用 `focus_stroke` 的线宽。`arrow_icon_color` 仍在 `select::Style` 上。例如 `style.active_border_stroke = stroke` 改为 `style.palette.focus_stroke = stroke`。
- `switch::Style` 的 `on_bg_color` 和 `off_bg_color` 改名为 `on_bg` 和 `off_bg`，与 `ButtonPalette`、`InputPalette` 中以 `_bg` 结尾的背景字段一致；同名的 builder 方法也一并改名。
- `text_edit::Style::icon_button_style` 改名为 `password_toggle_style`，表明它是密码显示/隐藏按钮的样式，与 `Options::password_toggle_aria_label` 的命名一致。
- `FormUi::field` 和 `field_with_error` 的 `render` 闭包新增第三个参数 `invalid: bool`，字段正在显示校验错误时为 true。把它传给控件即可画出无效状态，例如 `|ui, value, invalid| text_edit::render(ui, value, style, text_edit::Options::default().is_invalid(invalid))`；不需要时写 `|ui, value, _|`。由于控件在新值校验之前绘制，这个值来自上一遍的校验结果；结果变化时表单会请求重绘，边框会在一帧内跟上错误信息。
- `FormUi` 不再带生命周期参数：表单绘制期间它持有表单的 `FormState`。函数签名中的 `&mut FormUi<'_>` 改为 `&mut FormUi`；传给 `Form::show` 的闭包无需修改。

### 颜色选择器行为变更

- 颜色选择器弹窗改为饱和度／明度色板、色相条、可选透明度条，以及用于切换 HEX 和 RGB(A) 输入的 ghost button。透明度输入使用 `0–1`，替代原先透明度滑块的 `0–255` 刻度；RGB 输入仍为 `0–255` 整数。依赖旧弹窗布局或透明度刻度的 UI 自动化和使用说明需要相应更新。
- HEX 输入允许省略 `#`，合法输入在按 Enter 或失焦时规范化。关闭透明度时显示 `#rrggbb`，开启时显示 `#rrggbbaa`。合法输入仍实时更新颜色，非法草稿保留最后一个合法颜色，并在 Enter 或失焦时显示错误边框。错误文字需通过 `Options::error_message` 回调启用，由应用将 `ColorInputError` 转换为本地化的 `String`。
- `alpha` 和 `disabled` 从 `Style` 移到 `Options`（见不兼容变更），无损转换函数 `hex_to_rgba` / `rgba_to_hex` 为新增。

### 表单行为变更

- 在通过 `form.field` 或 `form.field_with_error` 注册的单行输入框中按回车，现在会请求提交；表单校验通过时，`submitted` 为 `true`。提交后焦点仍留在该输入框中。多行输入框按回车仍然换行，用输入法确认候选词时按下的回车也不会触发提交。如需保持原有行为，请使用 `Form::new(id).submit_on_enter(false)`。
- 新增 `Form::request_submit_id(ctx, id)` 和 `Form::request_reset_id(ctx, id)`，可以在表单内容之外请求提交或重置，例如对话框 footer 里的按钮；用 `show_with_state` 显示的表单改用 `FormState::request_submit` 和 `request_reset`。表单下一次显示时，会像 `FormUi::request_submit` 或 `request_reset` 一样处理这个请求；提交时字段的错误会在同一遍中显示。

### 文本输入框行为变更

- outline 和 flushed 变体的边框现在在悬停时加深，从 `InputPalette::border_stroke` 过渡到新增的 `hover_stroke`，与 `select` 触发器一致；多行输入框同样如此。subtle 变体没有边框，不受影响。
- 新增 `Options::is_invalid`，绘制方式与无效状态的 `select` 一致：用 `InputPalette::invalid_stroke` 代替常态边框，悬停时不变（subtle 变体会出现红色边框），聚焦环或 flushed 底线改为该颜色、`focus_stroke` 的线宽。可以根据自己的校验结果设置，也可以直接用 `Form::field` 传给闭包的 `invalid`。
- `render_multiline` 现在最多增长到 `Style::max_rows` 行（默认 `5`），超出后在框内滚动，边框和焦点环保持不动；以前会随内容无限增高。`rows` 仍表示最少显示的行数。设置 `.max_rows(None)` 可恢复无限增高；把 `.max_rows(Some(n))` 的 `n` 设为与 `rows` 相同，可得到类似 HTML textarea 的固定高度。逐项列出字段的 `text_edit::Style` 结构体字面量需补上 `max_rows` 字段。
- 密码输入框的 Tab 顺序改为先到输入框，再到显示/隐藏按钮，然后到下一个控件；之前是先到按钮。用鼠标点击该按钮时，焦点仍留在输入框中；用键盘切换时，焦点留在按钮上。

### 进度条行为变更

- `progress::Style::new` 的 `width` 默认值改为 `f32::INFINITY`，进度条会像 egui 的 `ProgressBar` 一样铺满可用宽度；以前默认宽 240。如需保持原来的尺寸，请设置 `.width(240.0)`。

### 分段控件行为变更

- 在从右到左的布局中（`egui::Layout::right_to_left`，或 `cross_align` 为 `Max` 的纵向布局），`segmented_control::render` 现在保持选项从左到右的顺序，并把整组放在行尾。以前 egui 的水平布局跟随父布局，选项被倒序绘制，按右方向键时选中项反而向左移动。在这种布局中选项不换行；整组宽度变化后的第一个 pass 会被丢弃并重绘。其他布局不受影响。

### 按钮行为变更

- `button::render` 现在与 egui 的 `Button` 一样，会填满布局分配给它的空间。在 justify 布局中（`cross_justify` 或 `main_justify`，例如 `egui::Layout::top_down_justified`），按钮会拉伸到整个槽位，内容按 `content_align` 放置；以前按钮按内容尺寸绘制，可点击区域却是更大的整个槽位。不在 justify 布局中时没有变化。如需在 justify 布局中保持内容尺寸，请把按钮包在非 justify 的布局里，例如 `ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| button::render(...))`。

### 无障碍与键盘行为变更

以下变更遵循 WAI-ARIA Authoring Practices 和 WCAG。除特别说明外无需修改代码，但可能影响 UI 自动化测试。

- `icon` 和 `avatar` 的默认 sense 改为 `Sense::hover()`，装饰用的图标和头像不再是 Tab 停留点。需要可点击时请传入 `Options::default().sense(egui::Sense::click())`；可点击的图标建议改用 `icon_button`。
- `tooltip::render` 显示的提示在目标获得键盘焦点时也会出现，按 Esc 可关闭，直到指针移开且焦点离开后才会再次显示。
- 处于 `Loading` 状态的 `button` 仍可聚焦但无法触发，按下后焦点不会丢失。禁用的按钮仍不可聚焦。
- `segmented_control` 现在整组只有一个 Tab 停留点，位于选中项上。←/→（以及 ↑/↓）选择上一个或下一个选项，到两端时循环。各选项以单选按钮的语义提供给屏幕阅读器。
- `dialog::render` 和 `drawer::render` 打开时把焦点移到第一个控件，Tab 和 Shift+Tab 在其中循环，关闭后焦点回到打开它们的控件。
- `select` 以及 `menu_button`/`icon_menu_button` 的弹窗支持键盘操作：回车、空格、↓ 或 ↑ 打开弹窗，并聚焦选中项或第一个选项；↓/↑ 在选项间移动（循环），Home/End 跳到首尾，回车或空格触发选项并关闭弹窗，Tab 或 Esc 关闭弹窗。关闭后焦点回到触发按钮。方向键只在本库的按钮和 select 选项之间移动，其他控件仍可用 Tab 访问。
- 键盘焦点环现在统一画在控件内侧，不会被裁剪，也不额外占用空间。焦点环与控件填充之间有一条 1px 的黑色或白色细线（取与焦点环对比度更高的一个，见 `FocusRing::separator_color`），因此在实心填充上也清晰可见，例如以前看不到焦点环的 calendar 选中日期。以前大多数焦点环画在控件外侧，并且会压住控件边缘。
- 按钮、图标按钮、开关、select 的触发按钮与选项、头像、窗口折叠按钮和菜单触发按钮，现在会通过 AccessKit 向屏幕阅读器提供角色、名称和状态（按下、选中、展开）。
- `field::render` 将标签与控件关联（相当于 `<label for>`），屏幕阅读器会把标签读作控件名称。`Form::field` 和 `field_with_error` 在显示错误时把字段标记为无效，并把错误信息关联为字段的描述（相当于 `aria-invalid` 和 `aria-describedby`）。设置了 `Options::is_invalid` 的 `text_edit` 和 `select` 在表单之外也会被标记为无效。
- `dialog::render` 和 `drawer::render` 以模态对话框提供给屏幕阅读器（`role="dialog"`、`aria-modal`）。`modal::render_header` 用其标题为所在对话框命名（相当于 `aria-labelledby`）。使用自定义 header 时，请在 dialog 或 drawer 的 `Options::aria_label` 中为它命名（相当于 `aria-label`）；两者同时存在时，屏幕阅读器读出标题。
- `tooltip::render` 把显示中的提示关联为目标控件的描述。`date_picker` 的触发按钮声明弹出对话框，弹出的日历是非模态对话框。日历中的日期会报告是否选中，今天以 `aria-current="date"` 的方式标记。
- `slider` 会报告最小值、最大值和步长。在聚焦的 slider 上按方向键时，焦点不再同时跳到相邻控件。
- 颜色选择器的饱和度/亮度平面和色相/透明度滑条现在会显示焦点环，并可用方向键调整（每次 1%，按住 Shift 为 10%）。它们以滑块的角色提供给屏幕阅读器，名称默认为英文，可通过 `color_picker::Options::aria_labels` 本地化。
- `switch` 不再响应 Enter 切换，与 `checkbox` 一致：空格、鼠标点击或点击其 `field` 标签可以切换，Enter 留给表单提交。
- `navigation` 的各项改为以链接（而不是切换按钮）提供给屏幕阅读器，当前项按 HTML `aria-current` 的方式标记（默认是 `Page`；页内目录可设置 `.current_kind(navigation::Current::Location)`）。用 `navigation::group(ui, label, ...)` 包住一组导航项，可将其作为带名称的导航地标。
- 新增 `theme_gen::audit(&theme)`，列出不满足 WCAG 对比度的颜色组合（`theme_gen::contrast_checks` 列出全部组合），分为错误（文字低于 4.5:1、焦点环对背景低于 3:1）和警告（surface 按钮文字对 `l0`；焦点环对其分隔线低于 9:1，此时按 WCAG 技巧 C40 无法保证在所有填充色上都可见）。`theme_gen::generate` 生成的主题没有错误。gallery 的主题（`examples/theme.json`）改用默认种子色重新生成并通过检测，因此配色略有变化，例如亮色模式的 primary 从 `#6B65F5` 变为 `#584EDC`。gallery 的主题生成器可以检测粘贴的 JSON，而不导入它。
- toast 现在是 live 区域：info 和 success 会在屏幕阅读器空闲时播报（`role="status"`），warning 和 error 会立即播报（`role="alert"`）。自动消失的计时除了鼠标悬停时，键盘焦点位于 toast 内时也会暂停。播报效果取决于平台的 AccessKit 适配器，eframe 的 web 版没有提供。

## 0.3.0

### 不兼容变更

- Toast 状态从进程级全局管理器迁移至 egui Context 的临时数据。不同 Context 的通知队列、位置、ID、自定义内容和动画状态相互独立；同一个 Context 的克隆句柄共享状态。Toast 不参与序列化持久化。
- `toast::create`、`custom`、`dismiss`、`set_position`、`info`、`success`、`warning` 和 `error` 的第一个参数现在必须是 `&egui::Context`。创建、关闭和渲染通知时应使用同一个 Context；通知 ID 仅在创建它的 Context 内有效。`toast::renderer(ui, theme)` 用法不变，使用 `ui.ctx()` 中的状态。

```rust
// 修改前
toast::success("保存成功");
toast::dismiss(id);

// 修改后
toast::success(ui.ctx(), "保存成功");
toast::dismiss(ui.ctx(), id);
```

后台任务可克隆应用的 Context 并传入其引用。修改 Toast 时会自动请求重绘。自定义 UI 回调仍可创建或关闭通知。
