---
title: checkbox
description: 开关一个选项，可以带标签。
---

<x-ecml of="checkbox" />

## 用法

`checkbox` 通过 `e-model` 编辑 `bool` `model`，支持 `size`（`sm`、`md`、`lg`）、`color`（色阶，默认 `primary`）、`disabled` 和 `indeterminate`，也都可以加冒号写成表达式。

`indeterminate` 用一条横线表示部分选中，与 HTML 相同：它不改变值，点击会勾选。元素内的文字会作为标签显示，并支持插值；没有文字时只绘制复选框本身。`aria_label` 会替代标签作为读屏器读出的名称，例如用 `todo` 的标题为没有文字的行内复选框命名，见[动态样式](dynamic-styling.md)的示例。

`label_style.size`、`font.weight`、`color`、`underline`、`strikethrough` 和 `font.family` 用 `text` 的取值设置文字样式。

<x-attrs of="checkbox" />
