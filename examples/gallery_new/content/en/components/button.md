---
title: Button
description: Starts an action. Four variants and three sizes, with disabled and loading states and an icon on either side.
---

<x-demo of="Component::Button" />

## Variants

Each variant has `sm`, `md` and `lg` presets, colored from the theme's primary scale.

```rust
let solid = button::Style::new_solid_md(theme);
let outline = button::Style::new_outline_md(theme);
let quiet = button::Style::new_ghost_sm(theme);
```

> [!TIP]
> `Style` is only the look. The state and the screen reader name go in `Options`, so one
> `Style` serves a button while it loads, when it is disabled, and when it is ready.

## Options

| Field | Type | Description |
| --- | --- | --- |
| `state` | `ButtonState` | `None`, `Disable` or `Loading` |
| `aria_label` | `Option<&str>` | The name screen readers announce; the button's text by default |

## In ECML

`<button>` takes the same choices as attributes: `variant`, `size`, `disabled` and
`loading`, with `@click` for the handler.

```html
<button variant="outline" :disabled="!dirty" @click="save">Save</button>
```
