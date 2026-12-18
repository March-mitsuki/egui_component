---
title: badge
description: 表示状态或数量的小标签。支持变体、颜色、图标和加载状态。
---

<x-ecml of="badge" />

## 用法

`badge` 使用 Rust `badge` 组件绘制一个小的圆角标签，文字就是标签的内容，支持插值。徽章默认只用来显示信息；写了 `@click` 时，它和 avatar 一样变成按钮，Tab 能停在它上面，读屏器也读作按钮。

`variant` 为 `solid`、`surface` 或 `outline`（默认 `solid`），`color` 接受颜色色阶，例如 `$theme.colors.green`（默认 `primary`）。`:icon_left` 和 `:icon_right` 接受用 `.bind` 注册的图标，或在两个图标之间选择的 `cond ? a : b`；只有图标的徽章必须写 `aria_label`。

`loading` 会在徽章里显示加载动画，默认在开头，写 `spinner_side="end"` 时在末尾。`aria_label` 会替代文字作为读屏器读出的名称，支持插值。`variant`、`color`、`loading`、`spinner_side` 和 `aria_label` 也可以加冒号写成表达式，见[动态样式](dynamic-styling.md)。

<x-attrs of="badge" />
