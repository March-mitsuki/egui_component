---
title: card
description: 把相关内容放在一起的面板。
---

<x-ecml of="card" />

## 用法

`card` 用 Rust `card` 组件的主题边框包住子元素：内边距、圆角、背景和描边都由主题决定。`size` 可以是 `sm`、`md`（默认）或 `lg`，加冒号时也可以写表达式，例如 `:size="enabled ? 'lg' : 'sm'"`。

`card` 把子元素从上到下排列；需要间距或其他方向时，在里面嵌套 `layout`。与块级元素类似，`card` 在纵向父布局中占满可用宽度，在横向行里则贴合内容。带 `id` 的 `card` 会把 `response` 交给 Rust 侧的 `View::response`，其 `rect` 覆盖整个卡片。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
frame.inner_margin (.left, .right, .top, .bottom)
frame.outer_margin (.left, .right, .top, .bottom)
frame.fill
frame.stroke.width
frame.stroke.color
frame.corner_radius (.nw, .ne, .sw, .se)
```
