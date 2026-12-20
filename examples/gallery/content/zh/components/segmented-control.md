---
title: Segmented Control
description: 从紧凑的选项组中选择一项。
---

<x-demo of="Component::SegmentedControl" />

## 颜色

`SegmentedControlStyle::builder().color(colors.green).build(ui)` 可以使用主题中的任意色阶。它的 `selected` 和 `unselected` 字段是完整的 `ButtonStyle`，也就是选项在两种状态下的外观。

<x-demo of="Component::SegmentedControl" example="colors" />

## 图标

`Choice::new(value, label).icon(icon)` 在文字前显示图标，`Choice::icon_only(value, icon, label)` 只显示图标，是一个正方形，读屏器按 `label` 朗读。两种都可以和纯文字选项放在同一组里，普通的 `(value, label)` 元组照样能用。

<x-demo of="Component::SegmentedControl" example="icons" />

<x-api of="segmented_control" />
