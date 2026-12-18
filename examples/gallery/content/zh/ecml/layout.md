---
title: layout
description: egui 的 Layout：子元素的方向、对齐、换行和间距。
---

<x-ecml of="layout" />

## 用法

`layout` 直接映射 egui：属性就是 `egui::Layout` 的字段，以及去掉 `set_` 前缀的 `Ui` setter。`main_dir` 可以是 `top_down`（默认）、`bottom_up`、`left_to_right` 或 `right_to_left`。

`right_to_left` 布局会占满一行的剩余部分，并把第一个子元素画在最右侧，所以在一行末尾嵌套一个它，就能把按钮推到行尾；它的 Tab 顺序也是从右往左。`cross_align` 和 `main_align` 可以是 `min`（默认）、`center` 或 `max`。

`main_wrap` 在下一个子元素放不下时另起一行。

`main_justify` 和 `cross_justify` 让每个子元素的槽位占满主轴或交叉轴；与 egui 相同，`main_align` 只在 `justify` 后的槽位内移动子元素，所以 `main_justify` 配合 `main_align="center"` 能让单个子元素居中，但不能让一组元素居中。

与 egui 的 `Button` 一样，按钮会填满 `justify` 后的槽位，文字则保持自己的尺寸。

`width` 和 `height` 同时设置最小值和最大值；`min_width` 和 `min_height` 只会把布局撑大；`max_width` 和 `max_height` 设置上限，较窄的区域由父布局的 `cross_align` 决定位置，所以父布局写 `cross_align="center"` 就能让内容列居中。

`take_available_width` 和 `take_available_height` 占满该轴的剩余空间。尺寸以及 `item_spacing.x`、`item_spacing.y` 都是非负的 `f32` 逻辑点，例如 `8.0`；未指定的间距轴继承父 `Ui`。

`disabled` 禁用所有子元素，`opacity`（`0.0` 到 `1.0`）让它们变淡。所有设置只影响当前布局及其后代；`bool`、尺寸、间距和 `opacity` 也可以加冒号写表达式。横向布局初始高度为一个控件的高度，并随内容增长。`layout` 不会滚动或裁剪子元素。

只有 `layout`、`frame`、`template`、`card`、`slot` 和引入的组件可以包含子元素。带 `id` 的 `layout` 会把 `response`（包括它分配到的区域）交给 Rust 侧的 `View::response`。

<x-attrs of="layout" />
