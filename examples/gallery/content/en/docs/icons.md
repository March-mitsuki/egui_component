---
title: Icons
description: The built-in icons components use, the full Lucide set behind a feature, and your own SVGs.
---

<x-demo of="Component::Icon" />

## Turn on the image loaders

Icons are SVG images. Call this once when the app starts:

```rust
egui_extras::install_image_loaders(&cc.egui_ctx);
```

## Lucide icons

Turn on the `lucide_icon` feature for every [Lucide](https://lucide.dev) icon. They are bundled in the crate, so nothing is downloaded at build or run time.

```rust
use egui_component::icon::lucide;

let heart = lucide::HEART;
// By its Lucide name, which lucide::NAMES lists.
let arrow = lucide::get("arrow-down").unwrap();
```

## Where icons go

An icon is an `egui::ImageSource`, so you can pass it to any component that takes one, and to egui's `Image`:

```rust
icon::render(ui, lucide::INBOX, icon::Style::new(theme), Default::default());
button::render(ui, "Next", button::Style::new_solid_md(theme).icon_right(ButtonIcon::Some(lucide::ARROW_RIGHT)), Default::default());
icon_button::render(ui, lucide::SETTINGS, "Settings", icon_button::Style::new_ghost_md(theme));
```

## Your own SVGs

Draw the SVG in white, with transparent fills where it should be empty. Components tint white to the color their style asks for, so the same file works in light and dark mode:

```rust
let logo = egui::include_image!("../assets/logo.svg");
```

> [!TIP]
> A button draws its icon in a square. Give a wide icon a square `viewBox`, or it is squeezed to fit.

## Built-in icons

Without the feature, `icon::ICONS` holds the few icons components need themselves, such as `close`, `arrow_down`, `success`, `warning` and `error`.
