---
title: icon_button
description: 只有图标的方形按钮，带给读屏器的名称。
---

<x-ecml of="icon_button" />

## 用法

`icon_button` 使用 Rust `icon_button` 组件，只绘制一个图标。`:icon` 必填，接受用 `.bind` 注册的图标，或在两个图标之间选择的 `cond ? a : b`。`aria_label` 也必填，因为按钮没有可见文字；它支持插值。

支持 `size`（`xs`、`sm`、`md`、`lg`）、`variant`（`solid`、`surface`、`outline`、`ghost`）、`color`（色阶，例如 `$theme.colors.red`，默认 `primary`）和 `@click`，也都可以加冒号写成表达式。

把它包在 [tooltip](tooltip.md) 里，就能在悬停和获得键盘焦点时显示提示。

<x-attrs of="icon_button" />
