---
title: scroll_area
description: 子元素超出可用空间时滚动显示。
---

<x-ecml of="scroll_area" />

## 用法

包住子元素的滚动区域，对应 Rust 的 `scroll_area` 组件。默认没有外框和内边距（`ScrollAreaStyle::builder().build(ui)`）；只写 `framed` 时使用卡片外框（`ScrollAreaStyle::builder().framed(true).build(ui)`）。`scroll_axes` 可以是 `vertical`、`horizontal` 或 `both`。

`max_height` 和 `min_height` 是 `f32` 类型的可选属性，因此也可以写 `none`；不写 `max_height` 时，最多占满剩余的高度。`auto_shrink` 同时设置两个方向，`auto_shrink.x` 和 `auto_shrink.y` 设置单个方向，默认都是 `true`。

`inner_frame.inner_margin` 以 `i8` 设置内容四周的边距，规则与 `frame` 的 `inner_margin` 相同，`.left`、`.right`、`.top`、`.bottom` 设置单边；`outer_frame`.* 设置边框和背景（见下方的样式字段）。

子元素从上往下排列，需要其他方向时在里面写 `layout`。`stick_to_bottom` 让视口在内容变高时停在底部，直到用户往上滚动，适合聊天；它里面的 `virtual_list` 会保持底部在视口内。

它的 `Response` 每帧保持同一个 `id`，所以 Rust 代码可以用 `scroll_area::scroll_to_bottom(ctx, view.response("id").unwrap().id)` 让它滚到底部，比如在按钮的 handler 里。

滚动位置跟随元素的 `id`，所以给它一个 `id`，修改模板时滚动位置也能保留。

<x-attrs of="scroll_area" />
