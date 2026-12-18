---
title: navigation
description: 侧边栏和目录里的链接，标出当前所在的一项。
---

<x-ecml of="navigation" />

## 用法

`navigation` 使用 Rust `navigation` 组件绘制一组导航项，整体是一个导航地标，读屏器按必填的 `aria_label` 读出它的名称。里面每个 `<nav_item>` 是一整行，读作链接，名称是它的文字。

`e-model` 和 [select](select.md) 一样接受 `String` model。`value` 等于 model 的那一项是当前项，点击其他项会写入它的 value，所以路由在 model 的 Rust setter 里处理。`current_kind` 决定当前项怎么读出：`page`（默认）用于侧边栏，`location` 用于目录，`step` 用于流程中的步骤。

`<nav_item>` 遵循和 [select 的选项](select.md)相同的规则：`value` 或 `:value`，文字是标签，可以写 `e-for` 和 `e-if`，也可以用 `<template>` 分组；导航项必须有文字。分组标题不是导航项：像示例那样，标题写成 `<text>`，每组写一个 `navigation`，几组共用同一个 model。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径。颜色是 `$theme` 颜色，长度为 `f32`，`radius` 为 `u8`。导航项的文字在 `text.` 下接受 `<text>` 的属性：`text.size`、`text.font_weight`、`text.color` 和 `text.font_family`。

每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
height
padding
radius
selected_background
hover_background
selected_hover_background
selected_color
```
