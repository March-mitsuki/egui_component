---
title: icon_button
description: A square button with only an icon and a name for screen readers.
---

<x-ecml of="icon_button" />

## Usage

`icon_button` draws only an icon with the Rust `icon_button` component. `:icon` is required and takes an icon registered with `.bind`, or `cond ? a : b` choosing between two. `aria_label` is required too, since the button has no `visible` text; it supports interpolation.

It accepts `size` (`xs`, `sm`, `md`, `lg`), `variant` (`solid`, `surface`, `outline`, `ghost`), `color` (a color scale such as `$theme.colors.red`; default primary), `tooltip` and `@click`, and the same with a colon. `tooltip` shows its text while the button is hovered or has keyboard focus, and Escape hides it; button takes `tooltip` too.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
width
height
icon_size
corner_radius (.nw, .ne, .sw, .se)
palette.normal_bg
palette.hover_bg
palette.active_bg
palette.text_color
palette.stroke.width
palette.stroke.color
```
