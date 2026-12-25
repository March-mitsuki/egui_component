---
title: Drag and Drop
description: Drag content, drop it on an area, and sort lists.
---

`egcpkg_dnd` makes content draggable, lets areas receive it, and sorts lists. Sort the fruit, move it to the other list, or drop it on the trash:

<x-package of="dnd" />

## Install

```sh
cargo add egcpkg_dnd
```

## The parts

| Part | Rust | ECML |
| --- | --- | --- |
| Content the user can drag, with a payload | `draggable::Draggable` | `<Draggable>` |
| An area that receives a payload | `droppable::Droppable` | `<Droppable>` |
| A list to sort, or to move items into | `sortable::Sortable` | `<Sortable>` |
| An item of such a list | `sortable::SortableItem` | `<SortableItem>` |
| The part of an item that starts the drag | `draggable::handle` | `<DragHandle>` |

## Good to know

- **It only reports drops.** You learn what was dropped and where it goes, and your code moves the data. For a move within one list, `move_within` does it for you.
- **Groups keep things apart.** An area only accepts payloads of its own type and `group`, so a board can sort both its columns and its cards.
- **Escape cancels a drag**, and the item glides back.
- **Lists scroll.** In a scroll area, holding an item near the edge scrolls the list.
- **You can build on it.** The `drag` module holds what the sortable list itself uses. [Grid Layout](grid-layout.md) is made with it.

## From ECML

Payloads are strings. On a drop, `Sortable` writes the payload to `dropped` and the position to `index`, then runs `on_drop`:

<x-ecml of="dnd" />

All options are in the [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_dnd).
