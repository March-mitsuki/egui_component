---
title: scroll_area
description: 子元素超出可用空间时滚动显示。
---

<x-ecml of="scroll_area" />

## 用法

包住子元素的滚动区域，对应 Rust 的 `scroll_area` 组件。默认没有外框和内边距（`Style::new`）；只写 `with_frame` 时使用卡片外框（`Style::new_with_frame`）。`scroll_axes` 可以是 `vertical`、`horizontal` 或 `both`。

`max_height` 和 `min_height` 是 `f32` 类型的可选属性，因此也可以写 `none`；不写 `max_height` 时，最多占满剩余的高度。`auto_shrink` 同时设置两个方向，`auto_shrink.x` 和 `auto_shrink.y` 设置单个方向，默认都是 `true`。

`inner_frame.inner_margin` 以 `i8` 设置内容四周的边距，规则与 `frame` 的 `inner_margin` 相同，`.left`、`.right`、`.top`、`.bottom` 设置单边；`outer_frame`.* 设置边框和背景（见下方的 `Style` 字段）。

子元素从上往下排列，需要其他方向时在里面写 `layout`。`stick_to_bottom` 让视口在内容变高时停在底部，直到用户往上滚动，适合聊天；它里面的 `virtual_list` 会保持底部在视口内。

它的 `Response` 每帧保持同一个 `id`，所以 Rust 代码可以用 `scroll_area::scroll_to_bottom(ctx, view.response("id").unwrap().id)` 让它滚到底部，比如在按钮的 handler 里。

滚动位置跟随元素的 `id`，所以给它一个 `id`，修改模板时滚动位置也能保留。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
outer_frame.inner_margin (.left, .right, .top, .bottom)
outer_frame.outer_margin (.left, .right, .top, .bottom)
outer_frame.fill
outer_frame.stroke.width
outer_frame.stroke.color
outer_frame.corner_radius (.nw, .ne, .sw, .se)
inner_frame.inner_margin (.left, .right, .top, .bottom)
inner_frame.outer_margin (.left, .right, .top, .bottom)
inner_frame.fill
inner_frame.stroke.width
inner_frame.stroke.color
inner_frame.corner_radius (.nw, .ne, .sw, .se)
```
