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

`BadgeStyle::from_theme(ui, BadgeVariant::Surface, Some(colors.blue))` 可以使用主题中的色阶。

<x-demo of="Component::Badge" example="colors" />

> [!TIP]
> Badge 只有一个尺寸。需要别的尺寸时改 `BadgeStyle` 的字段即可，比如 `height` 和
> `text_size`。

<x-api of="badge" />
