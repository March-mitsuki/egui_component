---
title: virtual_list
description: Draws only the rows in view, for lists of thousands of rows.
---

<x-ecml of="virtual_list" />

## Usage

`virtual_list` draws only the rows near the view of the scroll area around it, like the Rust `virtual_list` component. Put the `e-for` loop inside it, directly or through template, slot or `e-if`; a loop inside another element, such as a layout around the loop, is drawn in full.

Rows are told apart by their keys, measured when drawn, and estimated from the measured ones until then, so they may differ in `height`. overscan, an `f32` (default `120.0`), is how far past each edge of the view rows are still drawn; `estimated_height`, an `f32` (default `24.0`), is a row's `height` before any is measured.

anchor (default `true`) keeps what is in view still when rows above it change `height`, as when rows are inserted at the top; it needs the crate's `scroll_area`. The row holding keyboard focus is drawn even out of view. Rows stack top-down and the list is vertical only.

<x-attrs of="virtual_list" />
