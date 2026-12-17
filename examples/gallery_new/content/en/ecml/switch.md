---
title: switch
description: Turns a setting on or off at once.
---

<x-ecml of="switch" />

## Usage

`switch` edits a `bool` model through `e-model` and accepts `size` (`sm`, `md`, `lg`), `color` (a color scale such as `$theme.colors.green`; default primary), `disabled`, and the same with a colon. A switch draws no text, so name it for screen readers with `aria_label`, which supports interpolation.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
height
width
on_bg
off_bg
knob_color
```
