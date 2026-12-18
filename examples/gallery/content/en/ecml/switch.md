---
title: switch
description: Turns a setting on or off at once.
---

<x-ecml of="switch" />

## Usage

`switch` edits a `bool` model through `e-model` and accepts `size` (`sm`, `md`, `lg`), `color` (a color scale such as `$theme.colors.green`; default primary), `disabled`, and the same with a colon. A switch draws no text, so name it for screen readers with `aria_label`, which supports interpolation.

<x-attrs of="switch" />
