---
title: avatar
description: 圆形里的图片、首字母或图标。
---

<x-ecml of="avatar" />

## 用法

`avatar` 使用 Rust `avatar` 组件绘制一个人的圆形头像。`name` 必填：它是读屏器读出的名称；`url` 加载完成之前，或图片加载失败时，显示它的首字母。

`url` 可选，接受 egui 加载器能读取的任意图片 `URI`，例如启用 `egui_extras` 的 `http` feature 后的 `https://`。`size` 为 `sm`、`md` 或 `lg`（默认 `md`），`bg_color` 和 `text_color` 接受主题颜色。

`avatar` 默认是图像；用 `@click` 处理点击后，它成为一个按钮，可以用 Tab 聚焦。所有属性也都可以加冒号，所以列表的每一行可以显示自己的头像和名字。

## 样式字段

组件 Rust `Style` 的每个字段都是一个属性，属性名就是字段路径，在 `size`、`variant` 和 `color` 构造的预设之上生效。`Stroke` 写成 `.width` 和 `.color`；`corner_radius` 和边距可以写整体，也可以写单个部分（如 `.nw`、`.left`），单个部分优先于整体。

颜色是 `$theme` 颜色，长度为 `f32`，圆角为 `u8`，边距为 `i8`。每个字段也都可以加冒号写表达式。`focus_ring` 交给主题设置。这个标签接受：

```text
bg_color
text_color
```
