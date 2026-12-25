# egcpkg_dnd

Drag, drop and sort for `egui_component`, usable from Rust and from
[ECML](../examples/ecml_hello_world/README.md) templates. It is also the reference
for writing packages of your own.

| Feature | Rust | ECML |
|---|---|---|
| Content the user can drag, carrying a payload | `draggable::Draggable` | `<Draggable>` |
| An area that receives a dropped payload | `droppable::Droppable` | `<Droppable>` |
| A list whose items can be reordered, or moved in from another list | `sortable::Sortable` | `<Sortable>` |
| An item of such a list | `sortable::SortableItem` | `<SortableItem>` |
| The part of a draggable or item that starts the drag | `draggable::handle` | `<DragHandle>` |
| What other containers are built on | `drag` | |

The package only reports drops: what was dropped, and for a sortable, where it goes.
Moving the data is your code's job.

Dragging is animated. A lifted item follows the pointer where it was grabbed, slightly
enlarged over a shadow. In a sortable its place closes, and a gap opens where it would
land, sliding the other items aside; nothing is drawn in the gap. Away from every list,
the gap goes back to where the item came from. Let go, the item glides into its place:
where it was dropped, or back home. The gaps and the glide are `egui_component`'s springs:
`SortableStyle::animation` and `DraggableStyle::landing` set them, and `None` turns one
off. `DraggableStyle::lift_time` is how long lifting takes.

A payload has a type and a `group`. An area accepts only payloads of its type and
group, which defaults to `""`. That is how a board can sort its columns and its cards
without mixing them up.

## Installation

```sh
cargo add egcpkg_dnd
```

It has the same version as the `egui_component` it is for: use the two at the same
version. Its `ecml` feature is on by default; without ECML, add it with
`--no-default-features`.

## From Rust

The components follow `egui_component`'s convention: a builder with settings as
methods and `.show(ui, contents)` last. Each one's look is a plain-data `XStyle`,
built from the theme set with `egui_component::set_theme` by `XStyle::builder().build(ui)`
and passed whole with `.style(..)`; without it, the theme's look is used. To disable
one, draw it in `ui.add_enabled_ui(false, ..)`.

```rust,ignore
use egcpkg_dnd::{droppable::Droppable, sortable::{Sortable, SortableItem}};

// A list: the items of its group drawn inside it, in order.
let r = Sortable::new(Id::unique(("column", column.id)))
    .group("cards")
    .show::<u32, _>(ui, |ui| {
        for card in &column.cards {
            SortableItem::new(Id::unique(("card", card.id)), card.id)
                .group("cards")
                .show(ui, |ui| ui.add(Text::new(&card.title)));
        }
    });
if let Some(m) = r.moved {
    // m.payload: Arc<u32>; m.from: Some(index) if it came from this list; m.index: where it goes.
    state.move_card(*m.payload, column.id, m.index);
}

// An area that accepts a card.
let trash = Droppable::new()
    .group("cards")
    .show::<u32, _>(ui, |ui| ui.add(Text::new("Trash")));
if let Some(card) = trash.dropped { state.delete(*card.payload); }
```

- `Draggable::show` returns the response, `dragging`, and once the drag is over
  `stopped`: dropped, missed or cancelled. While the content is dragged it follows the
  pointer and its place stays empty; `.place(Place::Collapse)` leaves no place. Escape
  ends a drag without a drop. The whole content starts a drag, unless it draws a
  `draggable::handle`: then only the handle does, so a column can be dragged by its grip
  while its cards stay draggable.
- `SortableItem` is a `Draggable` that the `Sortable` of its group around it makes room
  for. A plain `Draggable` in a list is not one of its items.
- `Droppable::show` returns `active`, `over` and `dropped`; the last two hold the payload,
  the draggable's id and where the content is. The area is as wide as the space
  available, and is outlined while something it accepts is being dragged.
- `Sortable::show` returns `hovered` and `moved`. It sorts along the `Ui`'s main
  direction, so put it in a horizontal layout to sort sideways. By default it is
  framed and outlined like a droppable: thin while an item it accepts is dragged,
  strong while one is over it. `SortableStyle::builder().build(ui)` leaves it bare,
  for a list whose items are framed themselves, such as a row of columns. Running top
  down it is as wide as the space available, so an emptied list stays easy to hit;
  give it a minimum height as well. In a scroll area, an item held near the edge of
  the view, or just past it, scrolls the list toward it (`SortableStyle::auto_scroll_edge`
  and `auto_scroll_speed`; a speed of `0.0` turns it off). Draw the items one after
  another, straight in that `Ui` or in a `Ui` of the same direction, since a gap
  opens in the `Ui` an item is drawn in.
- `Move::index` counts positions in the list without the dragged item. Remove the
  item from where it was, then insert it at `index`. Within one list,
  `sortable::move_within(&mut items, from, index)` does both.

Of targets inside one another, only the innermost that accepts the payload gets it.

Without the `ecml` feature (`default-features = false`), the crate is its Rust
modules alone. [examples/rust_list.rs](examples/rust_list.rs) shows them without a
handle: each item is a card that drags as a whole, and each list is framed so it is
clear where items can be dropped. The kanban shows the other way, a column dragged by
its grip.

```sh
cargo run -p egcpkg_dnd --example rust_list
```

[examples/long_list.rs](examples/long_list.rs) is a list of 60 tasks in a scroll
area, to try dragging past the edge of the view:

```sh
cargo run -p egcpkg_dnd --example long_list
```

## Building a container of your own

The `drag` module is what `Sortable` itself is built on, and
[egcpkg_grid_layout](../egcpkg_grid_layout/README.md) too:

- `drag::current(ctx)` is the drag going on: its payload, `source`, `group`, the `rect` the
  content is drawn at, and a `phase`. It is still there in the frame it is `Released` or
  `Cancelled` in. `serial` differs for every drag, to key animations with.
- `drag::DropTarget::new(id).group(..).show::<P>(ui, rect)` makes any rectangle a target
  and draws nothing. Show it after what is inside it, so inner targets go first.
- `drag::auto_scroll(ui, rect, &AutoScroll { .. })` scrolls toward the edge an item is
  held at, along either axis or both.
- `drag::cancel(ctx)` ends the drag as Escape does.

```rust,ignore
let t = DropTarget::new(id).group("shapes").show::<Shape>(ui, canvas);
if let Some(over) = &t.over { draw_preview(ui, over.rect); }
if let Some(drop) = t.dropped { shapes.push(drop.payload.at(drop.rect.min)); }
```

## From ECML

```rust,ignore
let view = View::<State>::builder()
    .package(egcpkg_dnd::package())
    .load(ecml::source!("ui/board.ecml"))?;
```

```html
import Draggable from "egcpkg_dnd/draggable.ecml"
import DragHandle from "egcpkg_dnd/drag_handle.ecml"
import Droppable from "egcpkg_dnd/droppable.ecml"
import Sortable from "egcpkg_dnd/sortable.ecml"
import SortableItem from "egcpkg_dnd/sortable_item.ecml"
```

| Component | Props |
|---|---|
| `<Draggable>` | `payload: String`, `group: String = ""`, `disabled: bool = false` |
| `<Droppable>` | `dropped: &mut String`, `on_drop: fn()`, `group`, `disabled` |
| `<Sortable>` | `dropped: &mut String`, `index: &mut i32`, `on_drop: fn()`, `group`, `frame: bool = true`, `disabled` |
| `<SortableItem>` | as `<Draggable>` |
| `<DragHandle>` | none: inside a `<Draggable>` or `<SortableItem>`, only its content starts a drag |

ECML payloads are `String`s. On a drop, the component writes the payload to
`dropped` (and, for `Sortable`, where the item goes to `index`), then runs `on_drop`.
A row handler such as `:on_drop="column.move_card"` also tells you which list
received the drop. The `SortableItem`s of a `Sortable`'s group inside it are its items.
Rust and ECML share payloads: a `String` dragged from Rust code can be dropped on an
ECML `Droppable`, and the other way round.

```sh
cargo run -p egcpkg_dnd --example kanban
```

The [kanban example](examples/kanban/board.ecml) sorts cards within and across
columns, reorders whole columns by a grip icon (lucide's `grip-vertical` in a `<DragHandle>`), and archives a card dropped on a
`Droppable`. `cargo test -p egcpkg_dnd --examples` drives real drags in every
example.

## How the package is built

[src/package.rs](src/package.rs) makes the package with `#[ecml::widgets(dir = "ecml")]`:
the files in [ecml/](ecml/), and five Rust widgets that only this package's files can see:
`x-draggable`, `x-drag_handle`, `x-droppable`, `x-sortable` and `x-sortable_item`.

- Each widget calls the Rust function of the same name.
- A widget writes the caller's data through `#[model]` props and runs the caller's
  handler through the props in `handlers(..)`, so it never needs to know the state type.
- Each widget takes its egui id from `Cx::id()`, so two `Draggable`s with the same
  payload never clash.
- `disabled` is the attribute every `x-` tag takes: it disables the widget's `Ui`,
  and the widget reads that state.
