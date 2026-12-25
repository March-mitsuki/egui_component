---
title: Use a package
description: Install a package, match its version, and use it from Rust or ECML.
---

## Install it

```sh
cargo add egcpkg_dnd
```

Take the package with the same minor version as your egui_component. The official packages are released together with the main crate, so for them use exactly the same version.

```toml
[dependencies]
egui = "0.37"
egui_component = { version = "0.6.0", features = ["ecml"] }
egcpkg_dnd = "0.6.0"
```

> [!WARNING]
> All crates that draw must use the same egui. If the compiler says that it expected an `egui::Ui` and found another `egui::Ui`, two versions of egui are in the build. `cargo tree -d` shows which crate brings the second one.

## From Rust

Call the package's components in any egui `Ui`, like those of egui_component. They are drawn with the theme you set with `egui_component::set_theme`.

```rust
use egcpkg_dnd::{draggable::Draggable, droppable::Droppable};

Draggable::new(Id::unique("report"), "report.pdf".to_owned())
    .show(ui, |ui| ui.add(Text::new("report.pdf")));

let trash = Droppable::new().show::<String, _>(ui, |ui| ui.add(Text::new("Trash")));
if let Some(file) = trash.dropped {
    state.delete(&file.payload);
}
```

If you do not use ECML, turn off the package's default features, so nothing of ECML is compiled:

```sh
cargo add egcpkg_dnd --no-default-features
```

## From ECML

Turn on the `ecml` feature of egui_component, then register the package on the `View`. With the derive, name it in `#[view]`:

```rust
#[derive(ecml::Bind)]
#[view(package = egcpkg_dnd::package())]
struct State {
    /// What was dropped last.
    #[model]
    dropped: String,
}

#[ecml::bind]
impl State {
    #[on]
    fn delete(&mut self) {
        println!("Deleted {}", self.dropped);
    }
}

let view = ecml::View::<State>::derived().load(ecml::source!("ui/files.ecml"))?;
```

The builder does the same:

```rust
let view = ecml::View::<State>::builder()
    .package(egcpkg_dnd::package())
    .model("dropped", |s| s.dropped.clone(), |s, v| s.dropped = v)
    .on("delete", |s| s.delete())
    .load(ecml::source!("ui/files.ecml"))?;
```

A template then imports the package's files. An import that starts with `./` or `../` is a file of yours, and anything else starts with the name of a package:

```ecml
import Draggable from "egcpkg_dnd/draggable.ecml"
import Droppable from "egcpkg_dnd/droppable.ecml"

<layout item_spacing.y="8.0">
    <Draggable payload="report.pdf"><text>report.pdf</text></Draggable>
    <Droppable :dropped="dropped" :on_drop="delete"><text>Trash</text></Droppable>
</layout>
```

## Pass everything in

A package's files cannot see the names you registered, only the props you pass. In the template above, `Droppable` writes the payload to `dropped` and then runs `delete`, because those two were passed to it.

A package that builds on others brings them along. `egcpkg_grid_layout` uses `egcpkg_dnd`, for example, and you register only the former. To import files from `egcpkg_dnd` yourself, register it as well.

<x-actions primary="See an example" primary_href="example.md" secondary="Create a package" secondary_href="create.md" />
