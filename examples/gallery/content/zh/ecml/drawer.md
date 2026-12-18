---
title: drawer
description: 从窗口边缘滑出的面板。
---

<x-ecml of="drawer" />

## 用法

`drawer` 使用 Rust `drawer` 组件从侧边滑入面板，关闭时带动画。

用法和 `dialog` 相同：`e-model` 打开它，每种关闭请求都写入 `false`；用 `title`，或 #`header` 加 `aria_label` 为它命名；子元素是会滚动的 `body`，`<template #footer>` 固定在底部。

`$close`、`close_on_escape`、`close_on_backdrop`、`close_aria_label`、`backdrop_color` 和 `frame`.* 与 `dialog` 相同。

`side` 为 `left` 或 `right`（默认），`width` 设置面板宽度，`animation_duration` 设置滑动时长（秒，`0.0` 表示不要动画）。

<x-attrs of="drawer" />
