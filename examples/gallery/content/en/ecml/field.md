---
title: field
description: A label, a control and its help or error text.
---

<x-ecml of="field" />

## Usage

`field` draws a label and one control with the Rust field component: `text_edit`, select, slider, switch, checkbox, `segmented_control` or a Rust widget. The label names the control for screen readers, like an HTML label, and clicking it focuses the control or toggles a switch or checkbox; inside a field a `segmented_control's` group gets a name too.

label is required and supports interpolation. direction is horizontal (default, label on the left) or vertical (label above). `label_width` sets a horizontal label's `width` (default `120.0`). `label_style.size`, `font.weight`, `color`, underline, strikethrough, truncate and `font.family` style the label with text's values; checkbox takes `label_style`.* for its text as well.

The control is always drawn, so put `e-if` on the field rather than on the control. ECML has no class: to reuse a styled field, wrap it in a component.

<x-attrs of="field" />
