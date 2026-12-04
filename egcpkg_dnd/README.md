# egcpkg_dnd

Drag and drop for [ECML](../examples/ecml_hello_world/README.md) templates, as an
`egui_component` package. It is also the reference for writing packages of your
own.

```rust,ignore
let view = View::<State>::builder()
    .package(egcpkg_dnd::package())
    .load(ecml::source!("ui/board.ecml"))?;
```

```html
import Draggable from "egcpkg_dnd/draggable.ecml"
import DropZone from "egcpkg_dnd/drop_zone.ecml"
```

- `<Draggable payload="...">`: its content can be dragged, carrying the String
  `payload`.
- `<DropZone :dropped="..." :on_drop="...">`: a drop writes the payload to the
  `&mut String` `dropped`, then runs the `fn()` `on_drop`. Moving the data is the
  application's job, in that handler. The zone is outlined while a `Draggable` is
  dragged and highlighted while it is over the zone.

```sh
cargo run -p egcpkg_dnd --example kanban
```

The [kanban example](examples/kanban/board.ecml) moves cards between columns:
each column's drop zone runs a row handler, which reads the dropped card's id.
`cargo test -p egcpkg_dnd --example kanban` drives a real drag.

## How the package is built

[src/lib.rs](src/lib.rs) returns `ecml::package!("ecml")`, the files in
[ecml/](ecml/), with two Rust widgets only this package's files see:
`x-drag_source`, over egui's `dnd_drag_source`, and `x-drop_zone`, which declares
`dropped` with `.model::<String>()` and `on_drop` with `.handler()` so that it can
write the caller's data without knowing its state type. The payload has a type of
its own, so drop zones ignore what other code drags.
