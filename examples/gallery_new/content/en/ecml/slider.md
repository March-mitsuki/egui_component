---
title: slider
description: Picks a number from a range by dragging.
---

<x-ecml of="slider" />

## Usage

`slider` edits an `f32` model through `e-model` with the Rust slider component. min and max are required and form its range, like egui's `Slider::new`; they are `f32`, so write `0.0` rather than 0. step is the arrow-key increment (dragging is not snapped to it), `width` sets its `width`, and `disabled` and `aria_label` work as on other controls.

A slider fires no events: like switch, it only writes its model, so show the value with text interpolation. A constant max that is not greater than min is a load error; a bound range like that is reported while drawing, and the slider stops responding.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
height
track_height
thumb_radius
track_color
fill_color
thumb_color
thumb_stroke.width
thumb_stroke.color
```
