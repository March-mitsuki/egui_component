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

`BadgeStyle::builder().color(colors.blue).build(ui)` takes a color scale from the theme.

<x-demo of="Component::Badge" example="colors" />

> [!TIP]
> Badges come in one size. For another, change the fields of its `BadgeStyle`, such as
> `min_height` and `font.size`.

<x-api of="badge" />
