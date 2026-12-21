---
title: 组件样式
description: 从主题生成组件的样式，再改其中任何字段，从高度到配色。
---

## 来自主题

每个组件都有一个样式结构体，比如 `ButtonStyle`，用它的 builder 从主题生成。不设置样式时组件用默认的外观，比如按钮是实色、中号。`ButtonStyle::builder()` 接收决定外观的选项，比如 `.variant(..)`、`.size(..)` 和 `.color(..)`，每项都有默认值，`.build(ui)` 从 `ui` 读取主题和颜色模式：

```rust
use egui_component::components::button::{Button, ButtonStyle};
use egui_component::theme::{ButtonSize, ButtonVariant};

let ghost = ButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui);
ui.add(Button::new("Cancel").style(ghost));
```

<x-demo of="Component::Button" example="sizes" />

## 只改一个字段

样式是带公开字段的普通数据。从最接近的样式开始，再改不同的字段：

<x-demo of="Component::Button" example="custom" />

按钮的颜色在 `palette` 里，尺寸在 `metrics` 里，文字的字体在 `font` 里，所以也可以整个替换其中任何一个：

```rust
let mut style = ButtonStyle::builder().variant(ButtonVariant::Outline).build(ui);
style.metrics.min_height = 40.0;
style.font.weight = FontWeight::SemiBold;
```

## 做成自己的样式

如果一种样式在很多地方用到，就在应用里给它起个名字。它就是一个普通函数：

```rust
fn toolbar_button(ui: &egui::Ui) -> ButtonStyle {
    let mut style = ButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui);
    style.font.weight = FontWeight::Regular;
    style
}
```

## 样式和行为

样式只管外观。组件做什么在 builder 上设置：文字和图标、是否加载中、读屏软件读出的名字。禁用的组件用 egui 的 `ui.add_enabled` 添加，所以同一个样式适用于所有状态：

```rust
ui.add_enabled(false, Button::new("Save").style(style));
ui.add(Button::new("Saving").style(style).loading(true));
```

> [!TIP]
> 想改所有组件的外观，就改[主题](theming.md)。样式是给某一个组件，或应用里某一类组件用的。
