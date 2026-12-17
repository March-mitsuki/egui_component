---
title: card
description: A surface that groups related content.
---

<x-ecml of="card" />

## Usage

`card` wraps its children in the Rust card component's themed frame: the theme sets its padding, corner radius, background and border. `size` is `sm`, `md` (default) or `lg`, or with a colon an expression such as `:size="enabled ? 'lg' : 'sm'"`. A card stacks its children top-down; nest a layout for spacing or another direction.

Like a block element, a card in a vertical parent spans the available `width`, and in a row it fits its content. With an `id`, a card reports its response to `View::response` in Rust; its rect covers the whole card.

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
