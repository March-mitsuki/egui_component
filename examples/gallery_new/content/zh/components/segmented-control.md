---
title: Segmented Control
description: 从紧凑的选项组中选择一项。
---

<x-demo of="Component::SegmentedControl" />

## 颜色

`Style::new_color` 可以使用主题中的任意色阶。

<x-demo of="Component::SegmentedControl" example="colors" />

## 图标

`Choice::new(value, label).icon(icon)` 在文字前显示图标，`Choice::icon_only(value, icon, label)` 只显示图标，是一个正方形，读屏器按 `label` 朗读。两种都可以和纯文字选项放在同一组里，普通的 `(value, label)` 元组照样能用。

<x-demo of="Component::SegmentedControl" example="icons" />

<x-api of="segmented_control" />
