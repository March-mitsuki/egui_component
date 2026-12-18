---
title: segmented_control
description: 在并排的几个选项中选一个。
---

<x-ecml of="segmented_control" />

## 用法

`segmented_control` 使用 Rust `segmented_control` 组件，通过 `e-model` 编辑 `String` `model`。每个 `<choice value="...">` 是一个选项：选中它会把它的 `value` 写入 `model`，元素内的文字是选项标签，支持插值。

`value` 不能重复。`choice` 的规则见 `select` 页面：可以用 `e-for` 重复、用 `e-if` 按条件显示，也可以放进 `<template>` 分组。`model` 与所有 `value` 都不匹配时，没有选项被选中。整个分组是一个 Tab 停靠点，方向键移动选择。

`disabled` 和 `:disabled` 可以禁用它。

选项可以带图标。`:icon` 接受用 `.bind` 注册的图标（如 `icon::lucide::HOUSE`），也可以写 `cond ? a : b` 二选一，图标画在文字前面。有图标但没有文字的选项只显示图标，是一个正方形，必须写 `aria_label` 供读屏器朗读；某一帧图标为 `none` 时，它把这个标签当作文字显示。纯图标、图标加文字和纯文字的选项可以放在同一个分组里。有文字的选项以文字为名，不接受 `aria_label`；`select` 的选项不接受图标。

`color` 设置指示块的颜色色阶，如 `$theme.colors.red`（默认 primary）。`animation` 设置指示块滑到新选项的方式：`smooth`、`snappy`（默认）、`bouncy`，或 `none` 直接跳过去。两者都可以加冒号写表达式。选项排在一条底槽上，底槽由下面的 `track_*` 字段设置。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`，字重和 `<text>` 一样写名字，如 `medium`、`bold`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
selected.padding_x
selected.height
selected.corner_radius (.nw, .ne, .sw, .se)
selected.text_size
selected.font_weight
selected.icon_size
selected.gap
selected.content_align
selected.palette.normal_bg
selected.palette.hover_bg
selected.palette.active_bg
selected.palette.text_color
selected.palette.stroke.width
selected.palette.stroke.color
unselected.padding_x
unselected.height
unselected.corner_radius (.nw, .ne, .sw, .se)
unselected.text_size
unselected.font_weight
unselected.icon_size
unselected.gap
unselected.content_align
unselected.palette.normal_bg
unselected.palette.hover_bg
unselected.palette.active_bg
unselected.palette.text_color
unselected.palette.stroke.width
unselected.palette.stroke.color
track_fill
track_stroke.width
track_stroke.color
track_corner_radius (.nw, .ne, .sw, .se)
track_padding
gap
```
