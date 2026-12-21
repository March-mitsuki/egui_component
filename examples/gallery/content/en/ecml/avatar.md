---
title: avatar
description: A picture, initials or an icon in a circle.
---

<x-ecml of="avatar" />

## Usage

`avatar` draws a round picture of a person with the Rust avatar component. name is required: it is what screen readers announce, and its first letter is drawn until `image` loads, or in place of an image that does not. `image` is optional and takes any image URI egui's loaders read, such as `https://` with `egui_extras'` http feature.

`size` is `sm`, `md` or `lg` (default `md`), and `fill` and `text_color` take theme colors. An avatar is an image unless `@click` handles it; then it is a button that Tab reaches. All attributes also work with a colon, so a list can give each row its own picture and name.

<x-attrs of="avatar" />
