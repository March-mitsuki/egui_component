---
title: text
description: Text with a size, weight, color and interpolated values.
---

<x-ecml of="text" />

## Usage

`text` accepts `size`: a theme text `size` (xxs, `xs`, `sm`, `md`, `lg`, xl; default `md`) or heading, the large bold preset. `font_weight` takes thin, `extra_light`, light, regular, medium, `semi_bold`, bold, `extra_bold` or black, and overrides the preset's weight. `font_family` names a family registered with FontManager; an unknown one draws in the default family.

Double-brace interpolation displays any registered model or binding. Leading and trailing whitespace is trimmed; whitespace inside the text is preserved. `color` takes a theme `color` such as `$theme.colors.gray.l6` (default: the text `color`), and underline and strikethrough draw a 1-point line in the text `color`. `truncate="true"` keeps the text on one row and ends it with an ellipsis.

Text is selectable by default; `selectable="false"` turns that off. All of these also work with a colon, such as `:size` or `:truncate`; see [Dynamic styling](dynamic-styling.md). `@click` and `@double_click` run a handler, following egui's `clicked()` and `double_clicked()`; the second click of a double click also fires `@click`, as in browsers, before `@double_click`.

Text with an event is clickable and never selectable, so it rejects selectable. Tab can focus it so Space or Enter fires `@click`; a double click has no keyboard equivalent, so offer another way, such as a button.

<x-attrs of="text" />
