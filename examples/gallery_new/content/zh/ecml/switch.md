---
title: switch
description: 立即开启或关闭一个设置。
---

<x-ecml of="switch" />

## 用法

`switch` 通过 `e-model` 编辑 `bool` `model`，支持 `size`（`sm`、`md`、`lg`）、`color`（色阶，例如 `$theme.colors.green`，默认 `primary`）、`disabled`，也都可以加冒号写成表达式。

`switch` 不绘制文字，请用 `aria_label` 为读屏器命名，它支持插值。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
height
width
on_bg
off_bg
knob_color
```
