---
title: progress
description: A bar that shows how much of a task is done.
---

<x-ecml of="progress" />

## Usage

`progress` draws a bar with the Rust progress component. value is an `f32` from `0.0` to `1.0`, a literal or a binding; Rust computes the ratio. Without value the bar is indeterminate and animates. Like egui's ProgressBar it fills the available `width`; `width` caps it and `height` sets its thickness. `aria_label` names the bar for screen readers, which read it with the percentage.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
track_color
fill_color
```
