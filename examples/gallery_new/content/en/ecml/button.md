---
title: button
description: Starts an action. Sizes, variants, colors, icons and a loading state.
---

<x-ecml of="button" />

## Usage

`button` accepts `size` (`xs`, `sm`, `md`, `lg`), `variant` (`solid`, `surface`, `outline`, `ghost`), `width`, `disabled`, `loading` and `@click`. `:disabled` reads a registered `bool` and may be negated with `!`. A literal `disabled="true"` cannot be combined with `:disabled`. A `loading` button shows a spinner and ignores clicks but keeps keyboard focus; `disabled` wins when both are `true`.

`color` takes a color scale such as `$theme.colors.red` (default: primary). `size`, `variant`, `color` and `loading` also work with a colon; see [Dynamic styling](dynamic-styling.md). Labels support interpolation. `:icon_left` and `:icon_right` take an icon registered with `.bind`, such as `icon::lucide::HEART`, or `cond ? a : b` choosing between two; a button with only an icon needs `aria_label`.

`aria_label` replaces the label for screen readers and supports interpolation too, so each of many Delete buttons can be named after its row, as in the [Dynamic styling](dynamic-styling.md) demo. `tooltip` shows its text while the button is hovered or has keyboard focus, and supports interpolation and a colon.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8`, margins `i8`, and a font weight is a name as on `<text>`, such as `medium` or `bold`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
padding_x
height
corner_radius (.nw, .ne, .sw, .se)
text_size
font_weight
icon_size
gap
content_align
palette.normal_bg
palette.hover_bg
palette.active_bg
palette.text_color
palette.stroke.width
palette.stroke.color
```
