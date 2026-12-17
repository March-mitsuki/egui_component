---
title: select
description: 从控件下方展开的列表中选一个选项。
---

<x-ecml of="select" />

## 用法

`select` 使用 Rust `select` 组件，通过 `e-model` 编辑 `String` 或 `Option<String>` `model`。选项和 `segmented_control` 一样写成 `<choice>`：`value` 是选中时写入的值，文字是标签。

`choice` 可以像 `Vue` 的 `<option v-for>` 一样用 `e-for` 重复，并用 `:value` 取这一行的值；也可以用 `e-if` 按条件显示，或放进 `<template>` 分组。触发器显示选中项的标签；`model` 与所有选项都不匹配或为 `None` 时，显示 `placeholder`。

`size`、`color`、`width` 和 `popup_max_height` 设置样式，`disabled` 和 `is_invalid` 设置状态，`aria_label` 为它提供读屏器读出的名称。常量 `value` 重复会在加载时报错；循环产生的重复在绘制时报告，只保留第一个。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
height
padding_x
corner_radius (.nw, .ne, .sw, .se)
text_size
icon_size
gap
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
arrow_icon_size
arrow_icon_color
popup_gap
popup_frame.inner_margin (.left, .right, .top, .bottom)
popup_frame.outer_margin (.left, .right, .top, .bottom)
popup_frame.fill
popup_frame.stroke.width
popup_frame.stroke.color
popup_frame.corner_radius (.nw, .ne, .sw, .se)
```
