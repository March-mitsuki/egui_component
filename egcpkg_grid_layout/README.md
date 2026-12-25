# egcpkg_grid_layout

A grid of panels that the user moves and resizes, for `egui_component`, usable from Rust
and from [ECML](../examples/ecml_hello_world/README.md) templates. The width is divided
into as many columns as you like, and each panel covers some of the cells. It works like
react-grid-layout, and its dragging is [egcpkg_dnd](../egcpkg_dnd/README.md)'s.

## Installation

```sh
cargo add egcpkg_grid_layout
```

It has the same version as the `egui_component` it is for: use the two at the same
version. Its `ecml` feature is on by default; without ECML, add it with
`--no-default-features`.

## From Rust

```rust,ignore
use egcpkg_grid_layout::{GridItem, GridLayout, Layout, Placement, handle};

// Yours to keep and save. x, y, w and h are in cells.
let layout = Layout::new()
    .with("cpu", Placement::new(0, 0, 6, 4))
    .with("log", Placement::new(6, 0, 6, 8));

let r = GridLayout::new(Id::unique("dashboard"), &mut state.layout)
    .columns(state.columns)
    .row_height(40.0)
    .show(ui, |ui| {
        GridItem::new("cpu").min_size(3, 2).show(ui, |ui| {
            handle(ui, |ui| ui.add(Text::new("CPU"))); // Only the title starts a drag.
            draw_chart(ui);
        });
        GridItem::new("log").resizable(false).show(ui, draw_log);
    });
if r.changed {
    save(state.layout.to_json());
}
```

- While an item is held, the grid shows where it would go and the others make room. The
  `Layout` is written when the user lets go. Escape, or letting go outside the grid,
  leaves it as it was. `r.active` is the item held.
- `.compact(Compact::Vertical)`, the default, lets items rise into free room above them;
  `Compact::None` leaves them where they are put. Either way, an item in the way of the
  held one goes down.
- `.columns(..)` may change at any time. Items that no longer fit are shown narrower and
  stacked, and the `Layout` keeps the wider places until the user moves something.
  `layout.rescale(from, to)` changes it for good, keeping the proportions.
- An item the `Layout` does not know is put after the others, at its `default_size`, and
  `r.changed` tells. An item that is not drawn takes no room and keeps its place for when
  it is back; `layout.remove(key)` forgets it.
- `GridItem` takes `min_size`, `max_size`, `movable`, `resizable`, and `resize_edges` for
  other edges than the bottom right corner. To lock the whole grid, draw it in
  `ui.add_enabled_ui(false, ..)`.
- An item draws no frame of its own, and what does not fit its cells is cut off.
- Items slide with `egui_component`'s springs: set `GridLayoutStyle::animation` to another,
  or to `None` to move them at once.
- `Layout` is `serde`-ready and needs no `Ui`.

```sh
cargo run -p egcpkg_grid_layout --example rust_dashboard
```

Without the `ecml` feature (`default-features = false`), the crate is its Rust API alone.

## From ECML

```rust,ignore
let view = View::<State>::builder()
    .package(egcpkg_grid_layout::package())
    .model("layout", |s| s.layout.clone(), |s, v| s.layout = v)
    .load(ecml::source!("ui/dashboard.ecml"))?;
```

```html
import GridLayout from "egcpkg_grid_layout/grid_layout.ecml"
import GridItem from "egcpkg_grid_layout/grid_item.ecml"
import GridHandle from "egcpkg_grid_layout/grid_handle.ecml"
<GridLayout :layout="layout" columns="12" :on_change="save">
    <GridItem e-for="panel in panels" :item="panel.key" min_w="3" min_h="2">
        <GridHandle><text>{{ panel.title }}</text></GridHandle>
        <text>{{ panel.body }}</text>
    </GridItem>
</GridLayout>
```

| Component | Props |
|---|---|
| `<GridLayout>` | `layout: &mut String`, `on_change: Option<fn()>`, `columns: i32 = 12`, `row_height: f32 = 40.0`, `gap: f32 = 8.0`, `compact: bool = true`, `disabled` |
| `<GridItem>` | `item: String`, `default_w`, `default_h: i32 = 4`, `min_w`, `min_h: i32 = 1`, `max_w`, `max_h: i32 = 0` (no limit), `movable`, `resizable: bool = true`, `disabled` |
| `<GridHandle>` | none: inside a `<GridItem>`, only its content starts a drag |

`layout` is the text `Layout::to_json` gives. `""`, or text that is no layout, is an empty
one, whose items are placed one after another.

```sh
cargo run -p egcpkg_grid_layout --example dashboard
```
