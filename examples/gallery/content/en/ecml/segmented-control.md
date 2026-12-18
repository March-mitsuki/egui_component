---
title: segmented_control
description: Picks one of a few options laid out side by side.
---

<x-ecml of="segmented_control" />

## Usage

`segmented_control` edits a `String` model through `e-model` with the Rust `segmented_control` component. Each `<choice value="...">` is one option: choosing it writes its value to the model, and its text content, which supports interpolation, is its label. Values must be unique.

Choices follow the rules on the select page: they may repeat with `e-for`, branch with `e-if` and group inside `<template>`. A model matching no value selects nothing. The group is one Tab stop and the arrow keys move the selection. `disabled` and `:disabled` turn it off.

A choice may show an icon. `:icon` takes an icon registered with `.bind`, such as `icon::lucide::HOUSE`, or `cond ? a : b` choosing between two, and shows it before the text. A choice with an icon and no text shows the icon alone, as a square, and needs `aria_label`, which screen readers read; if its icon is `none` in a pass, it shows that label as text. Icon, icon-and-text and text choices mix in one group. A choice with text is named by its text, so it takes no `aria_label`, and the choices of a `select` take no icon.

`color` takes the indicator's color scale, such as `$theme.colors.red` (default: primary). `animation` sets how the indicator slides to a new choice: `smooth`, `snappy` (the default), `bouncy`, or `none` to move it at once. Both also work with a colon. The choices sit on a track, styled by the `track_*` fields below.

<x-attrs of="segmented_control" />

<x-attrs of="choice" heading="Attributes of `<choice>`" />
