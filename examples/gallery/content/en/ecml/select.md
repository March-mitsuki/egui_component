---
title: select
description: Picks one option from a list that opens below the control.
---

<x-ecml of="select" />

## Usage

`select` edits a `String` or `Option<String>` model through `e-model` with the Rust select component. Its options are `<choice>` elements, as in `segmented_control`: value is what choosing writes, and the text is the label. A `choice` may repeat with `e-for` and take its value from the row with `:value`, as with Vue's `<option v-for>`, branch with `e-if`, and group inside `<template>`.

The trigger shows the chosen label, or `placeholder` when the model matches no `choice` or is `None`. `size`, `color`, `width` and `popup_max_height` style it; `disabled` and `is_invalid` set its state, and `aria_label` names it for screen readers. Constant duplicate values are load errors; duplicates from loops are reported while drawing, and only the first is kept.

<x-attrs of="select" />

<x-attrs of="choice" heading="Attributes of `<choice>`" />
