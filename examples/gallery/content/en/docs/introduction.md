---
title: Introduction
description: Modern UI components for egui, with a theme and a full style system. Use them beside the widgets you already have.
---

<x-demo of="Component::Button" />

## What it is

egui_component is a set of UI components for [egui](https://github.com/emilk/egui): buttons, inputs, menus, dialogs, calendars and more. Each one is a plain function you call in your UI code, as you would call an egui widget, and each one draws in a modern style out of the box.

## Principles

- **Non-intrusive.** The library never takes over egui's global `Visuals`. Its components sit beside egui's own widgets, in any `eframe` app or custom egui integration.
- **Styled by default.** Every component has presets, such as `button::Style::new_solid_md(theme)`, so a first screen looks finished with no setup.
- **Fully adjustable.** A style is a plain struct. Start from a preset and change any field: height, padding, colors, corners, font weight.
- **Light and dark.** A theme holds both color modes, and you pass the one you want to each component.

## How a component is called

Every component follows the same shape: `render(ui, ..., style, options)`. The style says how it looks, and the options say how it behaves, such as whether it is disabled or what screen readers call it.

```rust
use egui_component::components::button;

if button::render(ui, "Save", button::Style::new_solid_md(theme), Default::default()).clicked() {
    save();
}
```

`theme` is a `&Theme`, one color mode of your app's theme. [Theming](theming.md) explains where it comes from.

## What comes with it

The core components need nothing extra. A few parts are optional Cargo features, so you only build what you use:

| Feature | Adds |
| --- | --- |
| `calendar` | `calendar` and `date_picker` |
| `code` | The syntax-highlighted `code` component |
| `lucide_icon` | The full set of Lucide icons |
| `markdown` | Markdown documents drawn with the theme |
| `ecml` | [ECML](../ecml/quick-start.md), a markup language for egui UI with hot reload |
| `full` | All of the above |

## Where to go next

- [Installation](installation.md) adds the crate and picks features.
- [Quick start](quick-start.md) builds a first window step by step.
- [Components](../components/accordion.md) shows every component with live examples and their code.
