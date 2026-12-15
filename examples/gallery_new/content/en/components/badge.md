---
title: Badge
description: A small rounded label for a status, a count or a version. Three variants in one size, with icons, a loading spinner and theme colors.
---

<x-demo of="Component::Badge" />

## With an icon

An icon can sit on either side of the text.

<x-demo of="Component::Badge" example="icons" />

## Loading

A loading badge shows a spinner in place of the icon on its side, at the start by default, and screen readers read it as busy.

<x-demo of="Component::Badge" example="loading" />

## Colors

The `_color` presets, such as `new_surface_color(theme, theme.colors.blue)`, take a color scale from the theme.

<x-demo of="Component::Badge" example="colors" />

> [!TIP]
> Badges come in one size. For another, change the fields, as in
> `badge::Style::new_outline(theme).height(24.0).text_size(14.0)`.

## Options

| Field | Type | Description |
| --- | --- | --- |
| `loading` | `bool` | Shows a spinner |
| `spinner_side` | `Side` | `Start` (default) or `End`: the side whose icon the spinner replaces |
| `sense` | `Sense` | `Sense::hover()` by default; `Sense::click()` makes it a button |
| `aria_label` | `Option<&str>` | The name screen readers announce; the badge's text by default |
