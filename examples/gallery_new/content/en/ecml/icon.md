---
title: icon
description: A Lucide icon or any image, sized and colored by the theme.
---

<x-ecml of="icon" />

## Usage

`icon` draws an image with the Rust icon component. `:icon` is required and takes an icon registered with `.bind`, or `cond ? a : b`. `box_size` is the space it takes and `icon_size` the drawn image, both `f32` (default: the theme's `md` text `size`); `color` takes a theme `color` such as `$theme.colors.fg.subtle`. An icon is decorative and skipped by screen readers unless `aria_label` names it.

To give it a background, wrap it in a frame.

<x-attrs of="icon" />
