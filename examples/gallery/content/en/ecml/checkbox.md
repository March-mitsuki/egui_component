---
title: checkbox
description: Turns one option on or off, with an optional label.
---

<x-ecml of="checkbox" />

## Usage

`checkbox` edits a `bool` model through `e-model` and accepts `size` (`sm`, `md`, `lg`), `color` (a color scale; default primary), `disabled` and indeterminate, and the same with a colon. indeterminate shows a dash for a partially selected group, as in HTML: it does not change the value, and a click checks the box.

Text content becomes its label and supports interpolation; without content only the box is drawn. `aria_label` names it for screen readers instead of the label, for example naming a row's box without content after its todo, as in the [Dynamic styling](dynamic-styling.md) demo. `label_style.size`, `font.weight`, `color`, underline, strikethrough and `font.family` style the text with text's values.

<x-attrs of="checkbox" />
