---
title: Segmented Control
description: Choose a single option from a compact group.
---

<x-demo of="Component::SegmentedControl" />

## Colors

`Style::new_color` takes any color scale from the theme.

<x-demo of="Component::SegmentedControl" example="colors" />

## Icons

`Choice::new(value, label).icon(icon)` shows an icon before the text, and `Choice::icon_only(value, icon, label)` shows the icon alone, as a square, which screen readers name by `label`. Both kinds mix with text choices in one group, and plain `(value, label)` pairs still work.

<x-demo of="Component::SegmentedControl" example="icons" />

<x-api of="segmented_control" />
