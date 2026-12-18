---
title: Styling components
description: Start from a preset, then change any field of a component's style, from its height to its palette.
---

## Presets

Every component has a `Style` with presets built from the theme. Buttons have one per variant and size, such as `new_solid_md` or `new_ghost_sm`, and one more per variant and size that takes a color scale, such as `new_solid_md_color(theme, theme.colors.red)`.

<x-demo of="Component::Button" example="sizes" />

## Change one field

A style is a plain struct with builder methods. Start from the preset closest to what you want, then change the fields that differ:

<x-demo of="Component::Button" example="custom" />

The fields are also public, so you can set them directly:

```rust
let mut style = button::Style::new_outline_md(theme);
style.height = 40.0;
style.font_weight = FontWeight::SemiBold;
```

## Make it your own preset

If a style comes up in many places, give it a name in your app. It is an ordinary function:

```rust
fn toolbar_button(theme: &Theme) -> button::Style {
    button::Style::new_ghost_sm(theme)
        .font_weight(FontWeight::Regular)
        .content_align(egui::Align::Min)
}
```

## Style and options

A component's look is in its `Style`, and its behavior is in its `Options`: whether it is disabled or loading, its name for screen readers, where a link opens. Options have defaults, so most calls pass `Default::default()`.

```rust
let options = button::Options::default().state(button::ButtonState::Loading);
button::render(ui, "Saving", button::Style::new_solid_md(theme), options);
```

> [!TIP]
> To change how every component looks, change the [theme](theming.md) instead. A style is for one component, or one kind of component in your app.
