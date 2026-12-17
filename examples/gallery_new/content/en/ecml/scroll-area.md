---
title: scroll_area
description: Scrolls its children when they are larger than the room they have.
---

<x-ecml of="scroll_area" />

## Usage

A scrolled viewport around its children, like the Rust `scroll_area` component. By default it has no frame or padding (`Style::new`); the bare `with_frame` uses the card frame (`Style::new_with_frame`). `scroll_axes` is vertical, horizontal or both.

`max_height` and `min_height` take `f32` and are optional, so they also take `none`; without `max_height` the area grows at most to the remaining `height`.

`auto_shrink` sets both axes and `auto_shrink.x` or `auto_shrink.y` one; they default to `true`. `inner_frame.inner_margin` sets the margin around the content as an `i8`, like frame's `inner_margin`, with `.left`, `.right`, `.top` and `.bottom` for one side; `outer_frame`.* styles the border and background (see `Style` fields below). Children stack top-down; nest a layout for another direction.

`stick_to_bottom` keeps the view at the bottom as the content grows, until the user scrolls up, as in a chat; inside it a `virtual_list` keeps the bottom in view. Its response keeps one `id`, so Rust code can scroll it to the bottom with `scroll_area::scroll_to_bottom(ctx, view.response("id").unwrap().id)`, for example from the handler of a button.

The scroll position follows the element's `id`, so give it an `id` to keep the position when the template changes.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
outer_frame.inner_margin (.left, .right, .top, .bottom)
outer_frame.outer_margin (.left, .right, .top, .bottom)
outer_frame.fill
outer_frame.stroke.width
outer_frame.stroke.color
outer_frame.corner_radius (.nw, .ne, .sw, .se)
inner_frame.inner_margin (.left, .right, .top, .bottom)
inner_frame.outer_margin (.left, .right, .top, .bottom)
inner_frame.fill
inner_frame.stroke.width
inner_frame.stroke.color
inner_frame.corner_radius (.nw, .ne, .sw, .se)
```
