---
title: Button
description: Starts an action. Four variants and four sizes, with disabled and loading states and an icon on either side.
---

<x-demo of="Component::Button" />

## Sizes

Four sizes from `xs` to `lg`, with the same height as inputs and selects of that size.

<x-demo of="Component::Button" example="sizes" />

## With an icon

An icon can sit on either side of the text.

<x-demo of="Component::Button" example="icons" />

## States

A disabled button is added with `ui.add_enabled(false, ..)`, and `.loading(true)` shows a spinner. Neither is part of the style, so one `ButtonStyle` serves every state.

<x-demo of="Component::Button" example="states" />

## Variants

`ButtonStyle::from_theme` takes a variant, a size and an optional color scale. The variants are neutral grays by default, and a scale from the theme, such as `colors.red`, colors them:

```rust
let solid = ButtonStyle::from_theme(ui, ButtonVariant::Solid, None, ButtonSize::Md);
let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
let red = theme::current(ui).colors.red;
let danger = ButtonStyle::from_theme(ui, ButtonVariant::Solid, Some(red), ButtonSize::Md);
```

> [!TIP]
> `ButtonStyle` is only the look: its `palette` holds the colors and its `metrics` the
> sizes. The text, icons, loading state and screen reader name are set on `Button`.

<x-api of="button" />
