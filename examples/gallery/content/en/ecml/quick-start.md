---
title: Quick start
description: Add ECML to an eframe app: a template, the state it reads, and one call to draw it.
---

Use ECML in a new eframe project: add the dependency, write a template, register its state, and show it. Every demo in this guide is editable and re-renders as you type.

## Installation

Enable the `ecml` feature of `egui_component`. ECML draws into any egui `Ui` and does not depend on eframe; this guide uses eframe as the host. Copy `theme.json` from the repository's examples folder, or create one with [the theme generator](../theme-generator).

```bash
cargo add egui_component --features ecml
cargo add eframe egui
```

## Write a template

Create `ui/counter.ecml` next to your `Cargo.toml`. A template has one root element. Double curly braces, as in the template below, insert a value, `e-model` binds an input to a value it can edit, and `@click` calls a handler. Give editable controls an `id` so their focus and cursor survive edits to the template.

```ecml
<!-- ui/counter.ecml -->
<layout item_spacing.y="8.0">
    <text size="heading">Hello, {{ name }}</text>
    <text_edit id="name" e-model="name" hint_text="Your name" />
    <layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
        <button id="increment" @click="increment">Increment</button>
        <text>{{ count }}</text>
    </layout>
</layout>
```

## Register state and load the view

Rust owns the state. Mark a field `#[model]` for a value the template may read and write, or `#[bind]` for a read-only one; mark a method of the `#[ecml::bind]` block `#[on]` for a handler. `derived` registers them, and a template can use nothing else. `source!` resolves the path relative to your `Cargo.toml`: native debug builds read the file and reload it when you save, while release and WASM builds embed it.

`load` checks the template against the registrations and returns an error with the file, line and column.

```rust
use egui_component::ecml;

#[derive(Default, ecml::Bind)]
struct State {
    #[model]
    name: String,
    #[bind]
    count: i64,
}

#[ecml::bind]
impl State {
    #[on]
    fn increment(&mut self) {
        self.count += 1;
    }
}

let view = ecml::View::<State>::builder()
    .derived()
    .load(ecml::source!("ui/counter.ecml"))?;
```

## Show it

Keep the `View` and the state in your application instead of rebuilding them each frame, and call `show` once per pass with a `Ui` and the state. Set the theme once, as for any component, with `egui_component::set_theme`. Run the app with `cargo run`, then edit `ui/counter.ecml` and save: the window updates without a restart, and the typed name and the count stay. Changes to Rust code or registrations still need a rebuild.

```rust
use egui_component::{ecml, theme::UiTheme};

struct App {
    state: State,
    view: ecml::View<State>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.view.show(ui, &mut self.state);
        });
    }
}

fn main() -> eframe::Result {
    let app = App {
        state: State::default(),
        view, // built as above
    };
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();
    eframe::run_native(
        "My app",
        Default::default(),
        Box::new(|cc| {
            egui_component::set_theme(&cc.egui_ctx, ui_theme);
            Ok(Box::new(app))
        }),
    )
}
```

## Try it

Every example on these pages can be edited: change the template under a preview and the preview follows as you type.

<x-ecml of="counter" />
