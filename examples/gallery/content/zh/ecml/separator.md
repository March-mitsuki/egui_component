---
title: separator
description: 分隔内容的细线。
---

<x-ecml of="separator" />

## 用法

`separator` 使用 Rust `separator` 组件，沿父布局的主轴画一条线：在 `top_down` 布局里是横线，在横向行里是竖线。`ratio` 是 `0.0` 到 `1.0` 之间的 `f32`（默认 `1.0`），按可用长度的比例设置线的长度。`separator` 不接受子元素。

<x-attrs of="separator" />
