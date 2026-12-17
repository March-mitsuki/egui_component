---
title: slider
description: 拖动来在一个范围内选择数值。
---

<x-ecml of="slider" />

## 用法

`slider` 通过 `e-model` 用 Rust `slider` 组件编辑 `f32` `model`。`min` 和 `max` 必填，组成它的范围，与 egui 的 `Slider::new` 一样；它们是 `f32`，所以要写 `0.0` 而不是 0。

`step` 是方向键每次的增量（拖动不会对齐到它），`width` 设置宽度，`disabled` 和 `aria_label` 与其他控件相同。`slider` 不触发事件：与 `switch` 一样只写入 `model`，要显示当前值就用文本插值。

常量的 `max` 不大于 `min` 时在加载时报错；binding 的范围出现这种情况时在绘制时报告，滑块不再响应。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
height
track_height
thumb_radius
track_color
fill_color
thumb_color
thumb_stroke.width
thumb_stroke.color
```
