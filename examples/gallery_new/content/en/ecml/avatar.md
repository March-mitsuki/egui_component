---
title: avatar
description: A picture, initials or an icon in a circle.
---

<x-ecml of="avatar" />

## Usage

`avatar` draws a round picture of a person with the Rust avatar component. name is required: it is what screen readers announce, and its first letter is drawn until url loads, or in place of an image that does not. url is optional and takes any image URI egui's loaders read, such as `https://` with `egui_extras'` http feature.

`size` is `sm`, `md` or `lg` (default `md`), and `bg_color` and `text_color` take theme colors. An avatar is an image unless `@click` handles it; then it is a button that Tab reaches. All attributes also work with a colon, so a list can give each row its own picture and name.

## Style fields

Each field of the component's Rust `Style` is an attribute named by its field path, applied over the preset that `size`, `variant` and `color` build. A `Stroke` is `.width` and `.color`; a `corner_radius` or margin is the whole value or one part, such as `.nw` or `.left`, and a part wins over the whole. Colors are `$theme` colors, lengths `f32`, radii `u8` and margins `i8`.

Every field also takes a colon expression. `focus_ring` is left to the theme. This tag takes:

```text
bg_color
text_color
```
