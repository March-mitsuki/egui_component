---
title: slider
description: 拖动来在一个范围内选择数值。
---

<x-ecml of="slider" />

## 用法

`slider` 通过 `e-model` 用 Rust `slider` 组件编辑 `f32` `model`。`min` 和 `max` 必填，组成它的范围，与 egui 的 `Slider::new` 一样；它们是 `f32`，所以要写 `0.0` 而不是 0。

`step` 是步长，拖动和方向键都只能选到整步的值，`width` 设置宽度，`disabled` 和 `aria_label` 与其他控件相同。`slider` 不触发事件：与 `switch` 一样只写入 `model`，要显示当前值就用文本插值。

常量的 `max` 不大于 `min` 时在加载时报错；binding 的范围出现这种情况时在绘制时报告，滑块不再响应。

<x-attrs of="slider" />
