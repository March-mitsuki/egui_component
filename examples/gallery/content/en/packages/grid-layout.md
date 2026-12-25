---
title: Grid Layout
description: A grid of panels that the user moves and resizes.
---

`egcpkg_grid_layout` divides the width into columns, and each panel covers some of the cells. The user moves and resizes the panels, and the others make room. It works like react-grid-layout.

<x-package of="grid_layout" />

## Install

```sh
cargo add egcpkg_grid_layout
```

## The parts

| Part | Rust | ECML |
| --- | --- | --- |
| The grid | `GridLayout` | `<GridLayout>` |
| A panel, by its key | `GridItem` | `<GridItem>` |
| The part of a panel that starts the drag | `handle` | `<GridHandle>` |
| Where each panel is | `Layout` | JSON in a `String` |

## Good to know

- **The layout is yours to save.** `layout.to_json()` and `Layout::from_json` turn it into text and back. It changes only when the user lets go, and `changed` tells you so.
- **The number of columns can change at any time**, for example with the width of the window. Panels that no longer fit are stacked, and return to their places when there is room again.
- **Panels rise into free room above them.** With `Compact::None` they stay where they are put.
- **Panels have limits.** Set `min_size` and `max_size`, or turn off moving or resizing for a panel.
- **A panel draws no frame.** Put a `Card` in it, or anything else.

## From ECML

`layout` is a string. Start with an empty one, and the panels are placed one after another:

<x-ecml of="grid_layout" />

All options are in the [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_grid_layout).
