---
title: avatar
description: 圆形里的图片、首字母或图标。
---

<x-ecml of="avatar" />

## 用法

`avatar` 使用 Rust `avatar` 组件绘制一个人的圆形头像。`name` 必填：它是读屏器读出的名称；`url` 加载完成之前，或图片加载失败时，显示它的首字母。

`url` 可选，接受 egui 加载器能读取的任意图片 `URI`，例如启用 `egui_extras` 的 `http` feature 后的 `https://`。`size` 为 `sm`、`md` 或 `lg`（默认 `md`），`bg_color` 和 `text_color` 接受主题颜色。

`avatar` 默认是图像；用 `@click` 处理点击后，它成为一个按钮，可以用 Tab 聚焦。所有属性也都可以加冒号，所以列表的每一行可以显示自己的头像和名字。

<x-attrs of="avatar" />
