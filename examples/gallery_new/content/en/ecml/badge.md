---
title: badge
description: A short label for a status or a count. Variants, colors, icons and a loading state.
---

<x-ecml of="badge" />

## Usage

`badge` draws a small rounded label with the Rust badge component; its text is the tag's content and supports interpolation. A badge only shows something unless `@click` handles it; then, as an avatar, it is a button that Tab reaches and screen readers read as one.

`variant` is `solid`, `surface` or `outline` (default `solid`), and `color` takes a color scale such as `$theme.colors.green` (default: primary). `:icon_left` and `:icon_right` take an icon registered with `.bind`, or `cond ? a : b` choosing between two; a badge with only an icon needs `aria_label`.

`loading` shows a spinner in the badge, at the start or, with `spinner_side="end"`, at the end. `aria_label` replaces the text for screen readers and supports interpolation. `variant`, `color`, `loading`, `spinner_side` and `aria_label` also work with a colon; see [Dynamic styling](dynamic-styling.md).

<x-attrs of="badge" />
