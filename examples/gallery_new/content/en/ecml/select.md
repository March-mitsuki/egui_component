---
title: select
description: Picks one option from a list that opens below the control.
---

<x-ecml of="select" />

## Usage

`select` edits a `String` or `Option<String>` model through `e-model` with the Rust select component. Its options are `<choice>` elements, as in `segmented_control`: value is what choosing writes, and the text is the label. A `choice` may repeat with `e-for` and take its value from the row with `:value`, as with Vue's `<option v-for>`, branch with `e-if`, and group inside `<template>`.

The trigger shows the chosen label, or `placeholder` when the model matches no `choice` or is `None`. `size`, `color`, `width` and `popup_max_height` style it; `disabled` and `is_invalid` set its state, and `aria_label` names it for screen readers. Constant duplicate values are load errors; duplicates from loops are reported while drawing, and only the first is kept.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
height
padding_x
corner_radius (.nw, .ne, .sw, .se)
text_size
icon_size
gap
palette.normal_bg
palette.hover_bg
palette.focus_bg
palette.text_color
palette.placeholder_color
palette.border_stroke.width
palette.border_stroke.color
palette.hover_stroke.width
palette.hover_stroke.color
palette.focus_stroke.width
palette.focus_stroke.color
palette.invalid_stroke.width
palette.invalid_stroke.color
arrow_icon_size
arrow_icon_color
popup_gap
popup_frame.inner_margin (.left, .right, .top, .bottom)
popup_frame.outer_margin (.left, .right, .top, .bottom)
popup_frame.fill
popup_frame.stroke.width
popup_frame.stroke.color
popup_frame.corner_radius (.nw, .ne, .sw, .se)
```
