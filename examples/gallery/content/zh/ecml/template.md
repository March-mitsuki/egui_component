---
title: template
description: 把元素分组，自身不绘制任何东西。
---

<x-ecml of="template" />

## 用法

`template` 只分组、不创建布局：子元素直接绘制到父级中，继承父级的方向和间距，所以横向 `layout` 里的 `template` 会让子元素留在同一行。用它可以把 `e-if`、`e-else-if`、`e-else` 或 `e-for` 一次作用到多个元素上。它只接受 `id` 和这些指令，不接受文本。

`template` 也可以作为根元素，让一个文件绘制多个顶层元素。直接写在组件标签里时，`<template #name>` 用来填充组件中名为 `name` 的 `slot`（见 `slot`）。和 HTML 的同名元素不同，它的内容总会被绘制。不提供 <> 简写。
