---
title: Introduction
description: Modern UI components for egui, with a theme and a full style system. Use them beside the widgets you already have.
---

<x-demo of="Component::Button" />

## What it is

egui_component is a set of UI components for [egui](https://github.com/emilk/egui): buttons, inputs, menus, dialogs, calendars and more. Each one is an egui widget you add to your UI code, as you would add egui's own, and each one draws in a modern style out of the box.

## Principles

- **Non-intrusive.** The library never takes over egui's global `Visuals`. Its components sit beside egui's own widgets, in any `eframe` app or custom egui integration.
- **Styled by default.** Every component takes its look from the theme, so a first screen looks finished with no setup.
- **Fully adjustable.** A style is a plain struct. Start from `ButtonStyle::builder().build(ui)` and change any field: height, margins, colors, corners, font weight.
- **Light and dark.** A theme holds both color modes, and components draw the one egui's visuals are in.

## How a component is called

Components are builders, as egui's own widgets are: make one with `new`, set what differs with its methods, and add it with `ui.add`, which returns an egui `Response`. Components that hold other content, such as a card or a dialog, end with `show` and a closure instead.

```rust
use egui_component::components::button::Button;

if ui.add(Button::new("Save")).clicked() {
    save();
}
```

The colors and sizes come from the theme your app sets once with `egui_component::set_theme`. [Theming](theming.md) explains what it holds, and [Styling components](styling.md) changes the look of one component.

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
