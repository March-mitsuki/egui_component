# egcpkg_dnd

Drag, drop and sort for `egui_component`, usable from Rust and from
[ECML](../examples/ecml_hello_world/README.md) templates. It is also the reference
for writing packages of your own.

| Feature | Rust | ECML |
|---|---|---|
| Content the user can drag, carrying a payload | `draggable::render` | `<Draggable>` |
| An area that receives a dropped payload | `droppable::render` | `<Droppable>` |
| A list whose items can be reordered, or moved in from another list | `sortable::render` | `<Sortable>` |

The package only reports drops: what was dropped, and for a sortable, where it goes.
Moving the data is your code's job.

A payload has a type and a `group`. An area accepts only payloads of its type and
group, which defaults to `""`. That is how a board can sort its columns and its cards
without mixing them up.

## From Rust

The components follow `egui_component`'s convention: `render(ui, ..., style, options,
contents)`, where `Style::new(theme)` builds the appearance and `Options` holds
`group` and `disabled`.

```rust,ignore
use egcpkg_dnd::{draggable, droppable, sortable};

// A list: the draggables of its group drawn inside it are its items, in order.
let r = sortable::render::<u32, _>(ui, Id::unique(("column", column.id)), sortable::Style::new(theme),
    sortable::Options::default().group("cards"), |ui| {
        for card in &column.cards {
            draggable::render(ui, Id::unique(("card", card.id)), card.id, draggable::Style::new(theme),
                draggable::Options::default().group("cards"), |ui| ui.label(&card.title));
        }
    });
if let Some(m) = r.moved {
    // m.payload: Arc<u32>; m.from: Some(index) if it came from this list; m.index: where it goes.
    state.move_card(*m.payload, column.id, m.index);
}

// An area that accepts a card.
let trash = droppable::render::<u32, _>(ui, droppable::Style::new(theme),
    droppable::Options::default().group("cards"), |ui| ui.label("Trash"));
if let Some(card) = trash.dropped { state.delete(*card); }
```

- `draggable::render` returns the response and `dragging`. While the content is
  dragged it follows the pointer, and its place in the layout stays empty.
- `droppable::render` returns `hovered` and `dropped`. The area is as wide as the
  space available, and is outlined while something it accepts is being dragged.
- `sortable::render` returns `hovered` and `moved`. It sorts along the `Ui`'s main
  direction, so put it in a horizontal layout to sort sideways. A line marks where the
  item would land. An empty list is only as large as its contents, so give it a
  minimum size to drop into.
- `Move::index` counts positions in the list without the dragged item. Remove the
  item from where it was, then insert it at `index`. Within one list,
  `sortable::move_within(&mut items, from, index)` does both.

Without the `ecml` feature (`default-features = false`), the crate is these three
modules alone. See [examples/rust_list.rs](examples/rust_list.rs):

```sh
cargo run -p egcpkg_dnd --example rust_list
```

## From ECML

```rust,ignore
let view = View::<State>::builder()
    .package(egcpkg_dnd::package())
    .load(ecml::source!("ui/board.ecml"))?;
```

```html
import Draggable from "egcpkg_dnd/draggable.ecml"
import Droppable from "egcpkg_dnd/droppable.ecml"
import Sortable from "egcpkg_dnd/sortable.ecml"
```

| Component | Props |
|---|---|
| `<Draggable>` | `payload: String`, `group: String = ""`, `disabled: bool = false` |
| `<Droppable>` | `dropped: &mut String`, `on_drop: fn()`, `group`, `disabled` |
| `<Sortable>` | `dropped: &mut String`, `index: &mut i32`, `on_drop: fn()`, `group`, `disabled` |

ECML payloads are `String`s. On a drop, the component writes the payload to
`dropped` (and, for `Sortable`, where the item goes to `index`), then runs `on_drop`.
A row handler such as `:on_drop="column.move_card"` also tells you which list
received the drop. The `Draggable`s of a `Sortable`'s group inside it are its items.
Rust and ECML share payloads: a `String` dragged from Rust code can be dropped on an
ECML `Droppable`, and the other way round.

```sh
cargo run -p egcpkg_dnd --example kanban
```

The [kanban example](examples/kanban/board.ecml) sorts cards within and across
columns, reorders the columns by their titles, and archives a card dropped on a
`Droppable`. `cargo test -p egcpkg_dnd --examples` drives real drags in both
examples.

## How the package is built

[src/package.rs](src/package.rs) returns `ecml::package!("ecml")`, the files in
[ecml/](ecml/), with three Rust widgets that only this package's files can see:
`x-draggable`, `x-droppable` and `x-sortable`.

- Each widget calls the Rust module of the same name.
- A widget writes the caller's data through `.model()` props and runs the caller's
  handler through `.handler()` props, so it never needs to know the state type.
- Each widget takes its egui id from `Cx::id()`, so two `Draggable`s with the same
  payload never clash.
- `disabled` is the attribute every `x-` tag takes: it disables the widget's `Ui`,
  and the widget reads that state.
