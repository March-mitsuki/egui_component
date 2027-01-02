---
title: text
description: Text with a size, weight, color and interpolated values.
---

<x-ecml of="text" />

## Usage

`variant` picks a preset: `body`, the default, or `heading`, large and bold. `size` takes a theme text size (`xxs`, `xs`, `sm`, `md`, `lg`, `xl`) in place of the preset's. For any other size write `font.size`, a number such as `20.0`, an `f32` binding or a theme size such as `$theme.text_size.xl`. `font.weight` takes thin, `extra_light`, light, regular, medium, `semi_bold`, bold, `extra_bold` or black. They apply in that order, `variant`, `size`, then `font.*`, however they are written. `font.family` names a font, as `font::set_default` takes; an unknown one draws in the default fonts.

Double-brace interpolation displays any registered model or binding. Leading and trailing whitespace is trimmed; whitespace inside the text is preserved. `color` takes a theme `color` such as `$theme.colors.gray.l6` (default: the text `color`), and underline and strikethrough draw a 1-point line in the text `color`. `truncate="true"` keeps the text on one row and ends it with an ellipsis.

Text is selectable as egui's `style.interaction.selectable_labels` says, which is on by default; `selectable="false"` or `"true"` decides for one text. All of these also work with a colon, such as `:size` or `:truncate`; see [Dynamic styling](dynamic-styling.md). `@click` and `@double_click` run a handler, following egui's `clicked()` and `double_clicked()`; the second click of a double click also fires `@click`, as in browsers, before `@double_click`.

Text with an event is clickable and never selectable, so it rejects selectable. Tab can focus it so Space or Enter fires `@click`; a double click has no keyboard equivalent, so offer another way, such as a button.

<x-attrs of="text" />
