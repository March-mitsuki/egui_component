---
title: button
description: 触发一个操作。尺寸、变体、颜色、图标和加载状态。
---

<x-ecml of="button" />

## 用法

`button` 支持 `size`（`xs`、`sm`、`md`、`lg`）、`variant`（`solid`、`surface`、`outline`、`ghost`）、`width`、`disabled`、`loading` 和 `@click`。`:disabled` 读取已注册的 `bool`，可以用 `!` 取反。

字面量 `disabled="true"` 不能与 `:disabled` 同时使用。`loading` 的按钮显示加载图标、不响应点击，但保留键盘焦点；与 `disabled` 同时为真时以 `disabled` 为准。`color` 接受一个色阶，例如 `$theme.colors.red`（默认 `primary`）。

`size`、`variant`、`color` 和 `loading` 也可以加冒号写成表达式，见[动态样式](dynamic-styling.md)。按钮文字支持插值。

`:icon_left` 和 `:icon_right` 接受用 `.bind` 注册的图标（例如 `icon::lucide::HEART`），或在两个图标之间选择的 `cond ? a : b`；只有图标的按钮必须写 `aria_label`。

`aria_label` 会替代按钮文字作为读屏器读出的名称，同样支持插值，因此多个 Delete 按钮可以分别按所在行命名，见[动态样式](dynamic-styling.md)的示例。`tooltip` 会在鼠标悬停或按钮获得键盘焦点时显示文字，支持插值，也可以加冒号写成表达式。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`，字重和 `<text>` 一样写名字，如 `medium`、`bold`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
padding_x
height
corner_radius (.nw, .ne, .sw, .se)
text_size
font_weight
icon_size
gap
content_align
palette.normal_bg
palette.hover_bg
palette.active_bg
palette.text_color
palette.stroke.width
palette.stroke.color
```
