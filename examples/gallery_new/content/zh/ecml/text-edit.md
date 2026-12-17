---
title: text_edit
description: 绑定到 String model 的单行或多行输入框。
---

<x-ecml of="text_edit" />

## 用法

`text_edit` 通过 `e-model` 编辑 `String` `model`，支持 `size`、`variant`（`subtle`、`outline`、`flushed`）、`color`（色阶，例如 `$theme.colors.red`）、`width`、`placeholder`、`disabled`、`read_only` 和 `is_invalid`。

只读的输入框可以获得焦点、选中和复制，但不能编辑，也不触发事件。`is_invalid` 与 `select` 一样画出红色的无效边框，并告诉读屏器当前值无效。

`input_type="password"` 会隐藏文字并加上显示/隐藏切换按钮；`password_toggle_aria_label` 用于本地化这个按钮的读屏器名称（默认 "`Show` `password`"）。

`size`、`variant`、`color`、`disabled`、`read_only`、`is_invalid` 和 `input_type` 也可以加冒号写成表达式。`placeholder` 和切换按钮的名称支持插值。未指定 `width` 时会占满可用宽度。

还支持 `@submit`、`@cancel`、`@blur` 和 `autofocus`，见下方的"事件"。

加上 `multiline` 即为多行输入框：`rows` 设置至少显示的行数（默认 4），`max_rows` 设置最多长到几行，超过后在框内滚动（默认 5，写 `none` 表示不限）；`input_type` 和 `@submit` 只用于单行。

没有可见标签时，用 `aria_label` 为输入框提供读屏器读出的名称；`placeholder` 不能代替名称，因为输入内容后它就不再显示。可编辑控件应设置显式 `id`，这样修改模板后焦点和光标仍能保留。

## 事件

有焦点的 `text_edit` 每次失去焦点时触发一个事件：按 Enter 触发 `@submit`，按 `Esc` 触发 `@cancel`，其他原因（如点击别处或按 Tab）触发 `@blur`。

没有注册对应的专用事件时改为触发 `@blur`，所以 `@submit="save"` `@blur="save"` 只会保存一次。handler 没有参数，也可以是 `todo.save` 这样的行 handler；它们在绘制结束后执行，每帧最多一次，能读到同一帧输入的文字。

带 `@submit` 的输入框按 Enter 后保持焦点，可以直接输入下一条。`autofocus="true"` 让输入框在出现时获得焦点：首次显示、`e-if` 切换到它所在的分支，或它所在的行被新增时。禁用的输入框不触发事件。

多行输入框不接受 `@submit`，因为 Enter 用于换行；Escape 仍会触发 `@cancel`。

<x-ecml of="text_events" />

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
padding_x
height
corner_radius (.nw, .ne, .sw, .se)
text_size
palette.normal_bg
palette.hover_bg
palette.focus_bg
palette.text_color
palette.placeholder_color
palette.border_stroke.width
palette.border_stroke.color
palette.hover_stroke.width
palette.hover_stroke.color
palette.focus_stroke.width
palette.focus_stroke.color
palette.invalid_stroke.width
palette.invalid_stroke.color
password_toggle_style.width
password_toggle_style.height
password_toggle_style.icon_size
password_toggle_style.corner_radius (.nw, .ne, .sw, .se)
password_toggle_style.palette.normal_bg
password_toggle_style.palette.hover_bg
password_toggle_style.palette.active_bg
password_toggle_style.palette.text_color
password_toggle_style.palette.stroke.width
password_toggle_style.palette.stroke.color
```
