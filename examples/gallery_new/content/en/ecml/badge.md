---
title: badge
description: A short label for a status or a count. Variants, colors, icons and a loading state.
---

<x-ecml of="badge" />

## Usage

`badge` draws a small rounded label with the Rust badge component; its text is the tag's content and supports interpolation. A badge only shows something unless `@click` handles it; then, as an avatar, it is a button that Tab reaches and screen readers read as one.

`variant` is `solid`, `surface` or `outline` (default `solid`), and `color` takes a color scale such as `$theme.colors.green` (default: primary). `:icon_left` and `:icon_right` take an icon registered with `.bind`, or `cond ? a : b` choosing between two; a badge with only an icon needs `aria_label`.

`loading` shows a spinner in the badge, at the start or, with `spinner_side="end"`, at the end. `aria_label` replaces the text for screen readers and supports interpolation. `variant`, `color`, `loading`, `spinner_side` and `aria_label` also work with a colon; see [Dynamic styling](dynamic-styling.md).

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` is the whole value or one part, such as `.nw`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8`, and a font weight is a name as on `<text>`, such as `medium` or `bold`.

Every field also takes a colon expression. This tag takes:

```text
height
padding_x
text_size
font_weight
icon_size
gap
corner_radius (.nw, .ne, .sw, .se)
palette.fill
palette.text_color
palette.stroke.width
palette.stroke.color
```
