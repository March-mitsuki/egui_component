---
title: dialog
description: 盖在页面上的模态窗口，由 bool model 控制打开。
---

<x-ecml of="dialog" />

## 用法

`dialog` 使用 Rust `dialog` 组件绘制居中的模态框。`e-model` 接收打开它的 `bool`；每种关闭请求（Escape、点击遮罩、标题栏的关闭按钮或 `$close`）都会给它写入 `false`，所以 setter 忽略 `false` 就能让对话框保持打开，例如还有未保存的修改时。

`title` 绘制标准标题栏，并为读屏器命名对话框；`close_aria_label` 为关闭按钮命名。子元素是 `body`，对话框达到屏幕高度时它会滚动；`<template #footer>` 放操作按钮；`<template #header>` 取代 `title`，这时用 `aria_label` 为对话框命名。

`@click="$close"`（或任何处理器属性）会关闭它所在的对话框，`$close` 也可以传给 `fn()` 属性。

`width` 和 `height` 设置尺寸（`none` 表示随内容），`close_on_escape` 和 `close_on_backdrop`（默认 `true`）可以关闭这两种方式，`backdrop_color` 和 `frame`.*（`frame` 的属性）设置样式。它在所写位置不占空间。

<x-attrs of="dialog" />
