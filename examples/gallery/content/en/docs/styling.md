---
title: Styling components
description: Start from the theme's style for a component, then change any field, from its height to its palette.
---

## From the theme

Every component has a style struct, such as `ButtonStyle`, made from the theme with its builder. Without one, a component uses its default: a solid, medium button, for example. `ButtonStyle::builder()` takes what picks the look, such as `.variant(..)`, `.size(..)` and `.color(..)`, each with a default, and `.build(ui)` reads the theme and the color mode from `ui`:

```rust
use egui_component::components::button::{Button, ButtonStyle};
use egui_component::theme::{ButtonSize, ButtonVariant};

let ghost = ButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui);
ui.add(Button::new("Cancel").style(ghost));
```

<x-demo of="Component::Button" example="sizes" />

## Change one field

A style is plain data with public fields. Start from the style closest to what you want, then change the fields that differ:

<x-demo of="Component::Button" example="custom" />

A button's colors are in `palette`, its sizes in `metrics` and its text's font in `font`, so you can also replace any of them whole:

```rust
let mut style = ButtonStyle::builder().variant(ButtonVariant::Outline).build(ui);
style.metrics.min_height = 40.0;
style.font.weight = FontWeight::SemiBold;
```

## Make it your own

If a style comes up in many places, give it a name in your app. It is an ordinary function:

```rust
fn toolbar_button(ui: &egui::Ui) -> ButtonStyle {
    let mut style = ButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui);
    style.font.weight = FontWeight::Regular;
    style
}
```

## Style and behavior

A style is only the look. What a component does is set on the builder: its text and icons, whether it is loading, its name for screen readers. A disabled component is added with egui's `ui.add_enabled`, so one style serves every state:

```rust
ui.add_enabled(false, Button::new("Save").style(style));
ui.add(Button::new("Saving").style(style).loading(true));
```

> [!TIP]
> To change how every component looks, change the [theme](theming.md) instead. A style is for one component, or one kind of component in your app.
