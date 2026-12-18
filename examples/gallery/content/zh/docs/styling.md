---
title: 组件样式
description: 从预设开始，再改组件样式里的任何字段，从高度到配色。
---

## 预设

每个组件都有一个 `Style`，以及从主题生成的预设。按钮每种变体和尺寸各有一个，比如 `new_solid_md` 或 `new_ghost_sm`，另外每种变体和尺寸还有一个接收色阶的版本，比如 `new_solid_md_color(theme, theme.colors.red)`。

<x-demo of="Component::Button" example="sizes" />

## 只改一个字段

样式是带构建方法的普通结构体。从最接近的预设开始，再改不一样的字段：

<x-demo of="Component::Button" example="custom" />

字段也是公开的，可以直接赋值：

```rust
let mut style = button::Style::new_outline_md(theme);
style.height = 40.0;
style.font_weight = FontWeight::SemiBold;
```

## 做成自己的预设

如果一个样式在很多地方用到，就在应用里给它起个名字。它就是一个普通函数：

```rust
fn toolbar_button(theme: &Theme) -> button::Style {
    button::Style::new_ghost_sm(theme)
        .font_weight(FontWeight::Regular)
        .content_align(egui::Align::Min)
}
```

## 样式和选项

组件的外观在 `Style` 里，行为在 `Options` 里：是否禁用或加载中、读屏软件读出的名字、链接在哪里打开。选项都有默认值，所以大多数调用传 `Default::default()`。

```rust
let options = button::Options::default().state(button::ButtonState::Loading);
button::render(ui, "Saving", button::Style::new_solid_md(theme), options);
```

> [!TIP]
> 想改变所有组件的外观，请改[主题](theming.md)。样式是给一个组件，或应用里某一类组件用的。
