---
title: field
description: 标签、控件以及帮助或错误文字。
---

<x-ecml of="field" />

## 用法

`field` 使用 Rust `field` 组件绘制一个标签和一个控件：`text_edit`、`select`、`slider`、`switch`、`checkbox`、`segmented_control` 或 Rust 控件。

标签像 HTML 的 `label` 一样为读屏器命名控件，点击标签会聚焦控件，或切换 `switch` 和 `checkbox`；放在 `field` 里的 `segmented_control` 整组也会有名称。`label` 必填，支持插值。

`direction` 为 `horizontal`（默认，标签在左）或 `vertical`（标签在上）。`label_width` 设置水平标签的宽度（默认 `120.0`）。

`label_style.size`、`font_weight`、`color`、`underline`、`strikethrough`、`truncate` 和 `font_family` 用 `text` 的取值设置标签样式；`checkbox` 也用 `label_style`.* 设置它的文字。

控件每次都会绘制，所以 `e-if` 要写在 `field` 上，而不是控件上。ECML 没有 `class`：要复用带样式的 `field`，就把它封装成组件。

<x-attrs of="field" />
