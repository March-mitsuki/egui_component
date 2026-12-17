---
title: segmented_control
description: Picks one of a few options laid out side by side.
---

<x-ecml of="segmented_control" />

## Usage

`segmented_control` edits a `String` model through `e-model` with the Rust `segmented_control` component. Each `<choice value="...">` is one option: choosing it writes its value to the model, and its text content, which supports interpolation, is its label. Values must be unique.

Choices follow the rules on the select page: they may repeat with `e-for`, branch with `e-if` and group inside `<template>`. A model matching no value selects nothing. The group is one Tab stop and the arrow keys move the selection. `disabled` and `:disabled` turn it off. To draw a track around the group, wrap it in a frame.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
selected.padding_x
selected.height
selected.corner_radius (.nw, .ne, .sw, .se)
selected.text_size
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
