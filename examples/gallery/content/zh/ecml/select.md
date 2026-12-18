---
title: select
description: 从控件下方展开的列表中选一个选项。
---

<x-ecml of="select" />

## 用法

`select` 使用 Rust `select` 组件，通过 `e-model` 编辑 `String` 或 `Option<String>` `model`。选项和 `segmented_control` 一样写成 `<choice>`：`value` 是选中时写入的值，文字是标签。

`choice` 可以像 `Vue` 的 `<option v-for>` 一样用 `e-for` 重复，并用 `:value` 取这一行的值；也可以用 `e-if` 按条件显示，或放进 `<template>` 分组。触发器显示选中项的标签；`model` 与所有选项都不匹配或为 `None` 时，显示 `placeholder`。

`size`、`color`、`width` 和 `popup_max_height` 设置样式，`disabled` 和 `is_invalid` 设置状态，`aria_label` 为它提供读屏器读出的名称。常量 `value` 重复会在加载时报错；循环产生的重复在绘制时报告，只保留第一个。

<x-attrs of="select" />

<x-attrs of="choice" heading="`<choice>` 的属性" />
