---
title: icon_button
description: A square button with only an icon and a name for screen readers.
---

<x-ecml of="icon_button" />

## Usage

`icon_button` draws only an icon with the Rust `icon_button` component. `:icon` is required and takes an icon registered with `.bind`, or `cond ? a : b` choosing between two. `aria_label` is required too, since the button has no `visible` text; it supports interpolation.

It accepts `size` (`xs`, `sm`, `md`, `lg`), `variant` (`solid`, `surface`, `outline`, `ghost`), `color` (a color scale such as `$theme.colors.red`; default primary) and `@click`, and the same with a colon. Wrap it in a [tooltip](tooltip.md) to show its name on hover and keyboard focus.

<x-attrs of="icon_button" />
