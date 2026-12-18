---
title: icon
description: 一个 Lucide 图标或任意图片，尺寸和颜色来自主题。
---

<x-ecml of="icon" />

## 用法

`icon` 使用 Rust `icon` 组件绘制一个图像。`:icon` 必填，接受用 `.bind` 注册的图标，或 `cond ? a : b`。

`box_size` 是它占用的空间，`icon_size` 是图像本身的大小，都是 `f32`（默认为主题的 `md` 文字大小）；`color` 接受主题颜色，例如 `$theme.colors.fg.subtle`。图标默认是装饰性的，读屏器会跳过，除非用 `aria_label` 命名。

如需背景，把它包在 `frame` 里。

<x-attrs of="icon" />
