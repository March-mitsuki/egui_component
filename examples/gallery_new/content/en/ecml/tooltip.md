---
title: tooltip
description: A short text shown while the element it wraps is hovered or keyboard-focused.
---

<x-ecml of="tooltip" />

## Usage

`tooltip` wraps exactly one element and draws it in its place. While that element is hovered or has keyboard focus, the Rust `tooltip` component shows `text` next to it, and Escape hides it until the pointer leaves and focus moves away. The element keeps its own id, events and accessible name, so `@click` and `View::response` work as before.

Any element works: a button, an icon button, a badge, a text or a Rust widget (`x-` tag). The Rust tooltip attaches to the element's response and takes no space, which is why the wrapper holds one element and not a group. `template`, `slot`, `dialog` and `drawer` cannot be wrapped, since they take no place of their own. `e-if` and `e-for` go on the `<tooltip>`, not on the element inside.

`text` supports interpolation. `:text` takes an expression, and `none` (or an `Option` binding that is `None`) leaves the element without a tooltip, as in the switch above.

## Style fields

The tooltip's look comes from the theme, so this tag accepts no style fields.
