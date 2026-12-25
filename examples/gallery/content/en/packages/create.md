---
title: Create a package
description: Write a small package from start to finish, and publish it on crates.io.
---

This page makes `egcpkg_rating`, a row of stars to click on. The name follows the pattern `egcpkg_<name>`, so people can find it.

```sh
cargo new --lib egcpkg_rating
```

```text
egcpkg_rating/
├── Cargo.toml
├── ecml/
│   └── rating.ecml
└── src/
    ├── lib.rs
    └── package.rs
```

## Set up Cargo.toml

```toml
[package]
name = "egcpkg_rating"
version = "0.6.1"
edition = "2024"
description = "Star ratings for egui_component."
license = "MIT"
keywords = ["egui", "egui_component"]

[features]
default = ["ecml"]
ecml = ["egui_component/ecml"]

[dependencies]
egui = "0.37"
egui_component = { version = "0.6.1", features = ["lucide_icon"] }
```

- Give it the minor version of the egui_component it is made for. The patch number is yours, for fixes at any time. Keep breaking changes for the next minor version.
- Put ECML behind a feature, so apps that only use Rust need not compile it.
- The keyword `egui_component` helps people find your package.

## Write the Rust API

Start with a function or type that works in any `Ui`. Take the colors from `theme::current(ui)`, so the package follows the app's theme.

```rust
// src/lib.rs
use egui::{Response, Ui};
use egui_component::{
    components::icon_button::{IconButton, IconButtonStyle},
    icon::lucide,
    theme::{self, ButtonVariant},
};

#[cfg(feature = "ecml")]
mod package;
#[cfg(feature = "ecml")]
pub use package::package;

/// Five stars. A click on one sets `value`, from 1 to 5.
pub fn rating(ui: &mut Ui, value: &mut i32) -> Response {
    let colors = theme::current(ui).colors;
    ui.horizontal(|ui| {
        for star in 1..=5 {
            let color = if star <= *value { colors.orange } else { colors.gray };
            let style = IconButtonStyle::builder()
                .variant(ButtonVariant::Ghost)
                .color(color)
                .build(ui);
            let button = IconButton::new(lucide::STAR, format!("{star} of 5"));
            if ui.add(button.style(style)).clicked() {
                *value = star;
            }
        }
    })
    .response
}
```

If your package only offers Rust, you are done, and can go straight to [publishing](#publish-it).

## Add the ECML part

Mark the widgets in an `impl` block with `#[ecml::widgets]`. This adds the function `Rating::package()`, which holds the widgets and every `.ecml` file in the folder.

```rust
// src/package.rs
use egui::{Response, Ui};
use egui_component::ecml::{self, Cx, Package};
use std::any::Any;

pub fn package<S: 'static>() -> Package<S> {
    Rating::package()
}

struct Rating;

#[ecml::widgets(dir = "ecml")]
impl Rating {
    #[widget(handlers(on_change: Option<fn()>))]
    fn rating(ui: &mut Ui, cx: &mut Cx<impl Any>, #[model] value: i32) -> Response {
        let mut new = value;
        let response = crate::rating(ui, &mut new);
        if new != value {
            cx.set("value", new);
            cx.call("on_change");
        }
        response
    }
}
```

- The parameters after `cx` are the props. One marked `#[model]` can be written with `cx.set`.
- `Cx<impl Any>` stands for the app's state, whose type you cannot know. Whatever you need comes in as a prop.
- If you build on another package, add `depends = other_package::package()` after `dir`.

Then write the component that apps import. It declares the props, and passes them on to the widget:

```ecml
<!-- ecml/rating.ecml -->
define Props {
    value: &mut i32,
    on_change: Option<fn()>,
}
<x-rating :value="value" :on_change="on_change" />
```

The tag `<x-rating>` can only be used inside this package. An app writes:

```ecml
import Rating from "egcpkg_rating/rating.ecml"

<Rating :value="stars" :on_change="save" />
```

## Try it

Add an example to the package and depend on it by path from an app. In debug builds, saving a `.ecml` file of the package updates the running app. Release and web builds embed the files.

## Publish it

```sh
cargo publish
```

Before you publish, check that:

- `cargo package --list` includes the `ecml/` files,
- it compiles with `--no-default-features`, if you have an `ecml` feature,
- it compiles for `wasm32-unknown-unknown`, if you want it to work on the web,
- the README says which egui_component and egui it is for.

Once it is on crates.io, [tell us](community.md) and we will list it here.

For a complete package to learn from, read the source of [egcpkg_dnd](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_dnd).
