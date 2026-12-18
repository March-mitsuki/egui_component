---
title: 图标
description: 组件使用的内置图标、通过 feature 提供的全套 Lucide 图标，以及你自己的 SVG。
---

<x-demo of="Component::Icon" />

## 打开图片加载器

图标是 SVG 图片。在应用启动时调用一次：

```rust
egui_extras::install_image_loaders(&cc.egui_ctx);
```

## Lucide 图标

打开 `lucide_icon` feature 就能使用全部 [Lucide](https://lucide.dev) 图标。图标打包在 crate 里，编译和运行时都不会下载。

```rust
use egui_component::icon::lucide;

let heart = lucide::HEART;
// 按 Lucide 名称取，lucide::NAMES 列出全部名称。
let arrow = lucide::get("arrow-down").unwrap();
```

## 图标用在哪里

图标是一个 `egui::ImageSource`，可以传给任何接收图片的组件，也可以传给 egui 的 `Image`：

```rust
icon::render(ui, lucide::INBOX, icon::Style::new(theme), Default::default());
button::render(ui, "Next", button::Style::new_solid_md(theme).icon_right(ButtonIcon::Some(lucide::ARROW_RIGHT)), Default::default());
icon_button::render(ui, lucide::SETTINGS, "Settings", icon_button::Style::new_ghost_md(theme));
```

## 自己的 SVG

用白色绘制 SVG，该空的地方填充透明。组件会把白色染成样式要求的颜色，所以同一个文件在亮色和暗色模式下都能用：

```rust
let logo = egui::include_image!("../assets/logo.svg");
```

> [!TIP]
> 按钮在一个正方形里绘制图标。宽的图标请用正方形的 `viewBox`，否则会被压扁。

## 内置图标

不打开 feature 时，`icon::ICONS` 里只有组件自己需要的几个图标，比如 `close`、`arrow_down`、`success`、`warning` 和 `error`。
