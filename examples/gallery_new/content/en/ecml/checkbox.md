---
title: checkbox
description: Turns one option on or off, with an optional label.
---

<x-ecml of="checkbox" />

## Usage

`checkbox` edits a `bool` model through `e-model` and accepts `size` (`sm`, `md`, `lg`), `color` (a color scale; default primary), `disabled` and indeterminate, and the same with a colon. indeterminate shows a dash for a partially selected group, as in HTML: it does not change the value, and a click checks the box.

Text content becomes its label and supports interpolation; without content only the box is drawn. `aria_label` names it for screen readers instead of the label, for example naming a row's box without content after its todo, as in the [Dynamic styling](dynamic-styling.md) demo. `label_style.size`, `font_weight`, `color`, underline, strikethrough and `font_family` style the text with text's values.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
box_size
corner_radius (.nw, .ne, .sw, .se)
checked_bg
border_color
check_color
gap
```
