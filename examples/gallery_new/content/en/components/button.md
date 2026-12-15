---
title: Button
description: Starts an action. Four variants and three sizes, with disabled and loading states and an icon on either side.
---

<x-demo of="Component::Button" />

## Sizes

Four sizes from `xs` to `lg`, with the same height as inputs and selects of that size.

<x-demo of="Component::Button" example="sizes" />

## With an icon

An icon can sit on either side of the text.

<x-demo of="Component::Button" example="icons" />

## States

Disabled and loading come from `Options`, so one `Style` serves every state.

<x-demo of="Component::Button" example="states" />

## Variants

Each variant has `xs`, `sm`, `md` and `lg` presets. They are neutral grays by default, and the `_color` presets, such as `new_solid_md_color(theme, theme.colors.primary)`, take a color scale from the theme.

```rust
let solid = button::Style::new_solid_md(theme);
let outline = button::Style::new_outline_md(theme);
let quiet = button::Style::new_ghost_sm(theme);
```

> [!TIP]
> `Style` is only the look. The state and the screen reader name go in `Options`, so one
> `Style` serves a button while it loads, when it is disabled, and when it is ready.

## Options

| Field | Type | Description |
| --- | --- | --- |
| `state` | `ButtonState` | `None`, `Disable` or `Loading` |
| `spinner_side` | `Side` | `Start` (default) or `End`: the side whose icon the loading spinner replaces |
| `aria_label` | `Option<&str>` | The name screen readers announce; the button's text by default |
