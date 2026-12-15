---
title: Button
description: 触发一个操作。四种变体、三种尺寸，支持禁用和加载状态，图标可以放在文字任意一侧。
---

<x-demo of="Component::Button" />

## 尺寸

从 `xs` 到 `lg` 四种尺寸，高度与同尺寸的输入框和选择器一致。

<x-demo of="Component::Button" example="sizes" />

## 带图标

图标可以放在文字任意一侧。

<x-demo of="Component::Button" example="icons" />

## 状态

禁用和加载状态来自 `Options`，同一个 `Style` 适用于所有状态。

<x-demo of="Component::Button" example="states" />

## 变体

每种变体都有 `xs`、`sm`、`md`、`lg` 四个尺寸的预设。默认是中性灰，带 `_color` 的预设（比如 `new_solid_md_color(theme, theme.colors.primary)`）可以使用主题中的色阶。

```rust
let solid = button::Style::new_solid_md(theme);
let outline = button::Style::new_outline_md(theme);
let quiet = button::Style::new_ghost_sm(theme);
```

> [!TIP]
> `Style` 只管外观，状态和屏幕阅读器读出的名称放在 `Options` 里。所以加载中、禁用和正常时可以共用同一个 `Style`。

## Options

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `state` | `ButtonState` | `None`、`Disable` 或 `Loading` |
| `spinner_side` | `Side` | `Start`（默认）或 `End`：加载转圈替换哪一侧的图标 |
| `aria_label` | `Option<&str>` | 屏幕阅读器读出的名称，默认用按钮文字 |
