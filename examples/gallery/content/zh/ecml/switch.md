---
title: switch
description: 立即开启或关闭一个设置。
---

<x-ecml of="switch" />

## 用法

`switch` 通过 `e-model` 编辑 `bool` `model`，支持 `size`（`sm`、`md`、`lg`）、`color`（色阶，例如 `$theme.colors.green`，默认 `primary`）、`disabled`，也都可以加冒号写成表达式。

`switch` 不绘制文字，请用 `aria_label` 为读屏器命名，它支持插值。

<x-attrs of="switch" />
