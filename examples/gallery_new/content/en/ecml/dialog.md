---
title: dialog
description: A modal window over the page, opened by a bool model.
---

<x-ecml of="dialog" />

## Usage

`dialog` draws a centered modal with the Rust dialog component. `e-model` takes the `bool` that opens it; every request to close (Escape, a backdrop click, the header's close button, or `$close`) writes `false` to it, so a setter that ignores `false` keeps the dialog open, for example while there are unsaved changes.

title draws the standard header and names the dialog for screen readers; `close_aria_label` names its close button. Its children are the body, which scrolls when the dialog reaches the screen `height`, and `<template #footer>` holds the actions; `<template #header>` replaces title, and then `aria_label` names the dialog.

`@click="$close"` (or any handler attribute) closes the dialog it is drawn in, and `$close` can be passed to a `fn()` prop. `width` and `height` set its `size` (`none` fits the content), `close_on_escape` and `close_on_backdrop` (default `true`) turn those off, and `backdrop_color` and frame.* (frame's attributes) style it. It takes no space where it is written.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
frame.inner_margin (.left, .right, .top, .bottom)
frame.outer_margin (.left, .right, .top, .bottom)
frame.fill
frame.stroke.width
frame.stroke.color
frame.corner_radius (.nw, .ne, .sw, .se)
```
