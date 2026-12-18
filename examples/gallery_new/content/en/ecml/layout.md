---
title: layout
description: egui's Layout: direction, alignment, wrapping and spacing for its children.
---

<x-ecml of="layout" />

## Usage

`layout` maps directly to egui: its attributes are `egui::Layout's` fields and the `Ui` setters without `set_`. `main_dir` is `top_down` (default), `bottom_up`, `left_to_right` or `right_to_left`. A `right_to_left` layout takes the rest of a row and draws its first child at the right edge, so nesting one at the end of a row pushes buttons to the end; its Tab order runs right to left too.

`cross_align` and `main_align` are min (default), center or max. `main_wrap` starts a new row when the next child does not fit. `main_justify` and `cross_justify` give each child's slot the whole main or cross axis; as in egui, `main_align` only moves a child within a justified slot, so `main_justify` with `main_align="center"` centers a single child, not a group.

Like egui's Button, a button fills its justified slot, while text keeps its `size`. `width` and `height` set both the minimum and the maximum; `min_width` and `min_height` only grow the layout; `max_width` and `max_height` cap it, and the parent's `cross_align` places a narrower box, so a parent with `cross_align="center"` centers a content column.

`take_available_width` and `take_available_height` fill the rest of that axis. Sizes, `item_spacing.x` and `item_spacing.y` are nonnegative `f32` logical points, such as `8.0`; unspecified spacing axes inherit from the parent `Ui`. `disabled` disables every child, and opacity (`0.0` to `1.0`) fades them.

Every setting affects only the layout and its descendants; the bools, sizes, spacing and opacity also take a colon expression. Horizontal layouts start at one control's `height` and grow with content. Layout does not scroll or clip children. Only layout, frame, template, card, slot and imported components accept child elements.

With an `id`, a layout reports its response, and so the region it allocated, to `View::response` in Rust.

<x-attrs of="layout" />
