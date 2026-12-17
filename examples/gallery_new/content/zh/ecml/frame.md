---
title: frame
description: egui 的 Frame：给子元素加边距、填充、描边和圆角。
---

<x-ecml of="frame" />

## 用法

`frame` 用 `egui::Frame` 包住子元素，只接受 `Frame` 的字段；各字段默认与 `Frame::new()` 相同：没有边距、填充、描边和圆角。

`inner_margin` 和 `outer_margin` 设置四边，`.left`、`.right`、`.top` 或 `.bottom` 覆盖单边；取值为 -128 到 127 的整数，因为 egui 的 `Margin` 使用 `i8`。

`fill` 和 `stroke.color` 接受 `$theme` 颜色路径，加冒号时也可以写表达式，例如 `:fill="enabled ? $theme.colors.primary.l1 : $theme.colors.gray.l1"`；`stroke.width` 是非负的 `f32`，例如 `1.0`。

每个字段也可以加冒号写表达式，所以边距可以来自 `i8` binding。与 egui 相同，描边宽度计入边距，位于外边距和内边距之间。`corner_radius` 设置四个圆角，`.nw`、`.ne`、`.sw` 或 `.se` 覆盖单个角，取值 0 到 255。

`frame` 没有自己的布局：子元素沿用父级布局，所以放在 `left_to_right` 行里时会从左到右排列。

要改变方向或间距，在里面嵌套 `layout`，与 Rust 里写 `Frame::show(ui, |ui| ui.with_layout(...))` 一样；`frame` 不接受 `main_dir` 等布局属性。

带 `id` 的 `frame` 会把 `response` 交给 Rust 侧的 `View::response`，其 `rect` 覆盖整个 `frame`，包括外边距。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
inner_margin (.left, .right, .top, .bottom)
outer_margin (.left, .right, .top, .bottom)
fill
stroke.width
stroke.color
corner_radius (.nw, .ne, .sw, .se)
```
