---
title: button
description: Starts an action. Sizes, variants, colors, icons and a loading state.
---

<x-ecml of="button" />

## Usage

`button` accepts `size` (`xs`, `sm`, `md`, `lg`), `variant` (`solid`, `surface`, `outline`, `ghost`), `width`, `disabled`, `loading` and `@click`. `:disabled` reads a registered `bool` and may be negated with `!`. A literal `disabled="true"` cannot be combined with `:disabled`. A `loading` button shows a spinner and ignores clicks but keeps keyboard focus; `disabled` wins when both are `true`.

`color` takes a color scale such as `$theme.colors.red` (default: primary). `size`, `variant`, `color` and `loading` also work with a colon; see [Dynamic styling](dynamic-styling.md). Labels support interpolation. `:icon_left` and `:icon_right` take an icon registered with `.bind`, such as `icon::lucide::HEART`, or `cond ? a : b` choosing between two; a button with only an icon needs `aria_label`.

`aria_label` replaces the label for screen readers and supports interpolation too, so each of many Delete buttons can be named after its row, as in the [Dynamic styling](dynamic-styling.md) demo. To show a tooltip on hover and keyboard focus, wrap the button in a [tooltip](tooltip.md).

<x-attrs of="button" />
