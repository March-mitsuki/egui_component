---
title: Badge
description: 小巧的圆角标签，用来显示状态、数量或版本。三种变体、一种尺寸，支持图标、加载转圈和主题色。
---

<x-demo of="Component::Badge" />

## 带图标

图标可以放在文字任意一侧。

<x-demo of="Component::Badge" example="icons" />

## 加载中

加载中的 badge 会用转圈替换所在一侧的图标，默认在开头；屏幕阅读器会读出忙碌状态。

<x-demo of="Component::Badge" example="loading" />

## 颜色

带 `_color` 的预设（比如 `new_surface_color(theme, theme.colors.blue)`）可以使用主题中的色阶。

<x-demo of="Component::Badge" example="colors" />

> [!TIP]
> Badge 只有一个尺寸。需要别的尺寸时改字段即可，比如
> `badge::Style::new_outline(theme).height(24.0).text_size(14.0)`。

<x-api of="badge" />
