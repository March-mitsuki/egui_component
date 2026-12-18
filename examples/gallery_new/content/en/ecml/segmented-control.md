---
title: segmented_control
description: Picks one of a few options laid out side by side.
---

<x-ecml of="segmented_control" />

## Usage

`segmented_control` edits a `String` model through `e-model` with the Rust `segmented_control` component. Each `<choice value="...">` is one option: choosing it writes its value to the model, and its text content, which supports interpolation, is its label. Values must be unique.

Choices follow the rules on the select page: they may repeat with `e-for`, branch with `e-if` and group inside `<template>`. A model matching no value selects nothing. The group is one Tab stop and the arrow keys move the selection. `disabled` and `:disabled` turn it off.

A choice may show an icon. `:icon` takes an icon registered with `.bind`, such as `icon::lucide::HOUSE`, or `cond ? a : b` choosing between two, and shows it before the text. A choice with an icon and no text shows the icon alone, as a square, and needs `aria_label`, which screen readers read; if its icon is `none` in a pass, it shows that label as text. Icon, icon-and-text and text choices mix in one group. A choice with text is named by its text, so it takes no `aria_label`, and the choices of a `select` take no icon.

`color` takes the indicator's color scale, such as `$theme.colors.red` (default: primary). `animation` sets how the indicator slides to a new choice: `smooth`, `snappy` (the default), `bouncy`, or `none` to move it at once. Both also work with a colon. The choices sit on a track, styled by the `track_*` fields below.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `color` builds. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8`, margins `i8`, and a font weight is a name as on `<text>`, such as `medium` or `bold`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
selected.padding_x
selected.height
selected.corner_radius (.nw, .ne, .sw, .se)
selected.text_size
selected.font_weight
selected.icon_size
selected.gap
selected.content_align
selected.palette.normal_bg
selected.palette.hover_bg
selected.palette.active_bg
selected.palette.text_color
selected.palette.stroke.width
selected.palette.stroke.color
unselected.padding_x
unselected.height
unselected.corner_radius (.nw, .ne, .sw, .se)
unselected.text_size
unselected.font_weight
unselected.icon_size
unselected.gap
unselected.content_align
unselected.palette.normal_bg
unselected.palette.hover_bg
unselected.palette.active_bg
unselected.palette.text_color
unselected.palette.stroke.width
unselected.palette.stroke.color
track_fill
track_stroke.width
track_stroke.color
track_corner_radius (.nw, .ne, .sw, .se)
track_padding
gap
```
