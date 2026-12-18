---
title: Button
description: 触发一个操作。四种变体、四种尺寸，支持禁用和加载状态，图标可以放在文字任意一侧。
---

<x-demo of="Component::Button" />

## 尺寸

从 `xs` 到 `lg` 四种尺寸，高度与同尺寸的输入框和选择器一致。

<x-demo of="Component::Button" example="sizes" />

## 带图标

图标可以放在文字任意一侧。

<x-demo of="Component::Button" example="icons" />

## 状态

禁用的按钮用 `ui.add_enabled(false, ..)` 添加，`.loading(true)` 显示加载图标。两者都不属于样式，所以同一个 `ButtonStyle` 适用于所有状态。

<x-demo of="Component::Button" example="states" />

## 变体

`ButtonStyle::from_theme` 接收变体、尺寸和可选的色阶。默认是中性灰，传入主题中的色阶（比如 `colors.red`）就会用它上色：

```rust
let solid = ButtonStyle::from_theme(ui, ButtonVariant::Solid, None, ButtonSize::Md);
let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
let red = theme::current(ui).colors.red;
let danger = ButtonStyle::from_theme(ui, ButtonVariant::Solid, Some(red), ButtonSize::Md);
```

> [!TIP]
> `ButtonStyle` 只管外观：`palette` 是颜色，`metrics` 是尺寸。文字、图标、加载状态和屏幕阅读器读出的名称都在 `Button` 上设置。

<x-api of="button" />
