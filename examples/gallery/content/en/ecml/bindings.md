---
title: Bind state and handle events
description: Rust registers values, models and handlers; a template reaches only what is registered.
---

<x-ecml of="counter" />

## Usage

`model` exposes a readable and writable value: its getter returns the value, cloning a field or computing one, and its setter receives an owned value. A computed model such as "all done" can set every row in its setter. `bind` exposes a read-only value or calculation. `on` registers a synchronous handler receiving the state.

Supported value types are `String`, `bool`, `i32`, `i64` and icons (`egui::ImageSource`, such as `icon::lucide::HEART`), which button's `:icon_left` uses. `true` and `false` are reserved for literals and cannot be registered. Templates reach nothing that is not registered, and calculations belong in `bind` getters rather than template expressions.

Derive `ecml::Bind` to write this next to the state itself: mark fields `#[model]` or `#[bind]`, and the methods of an `#[ecml::bind]` block `#[bind]`, `#[model(set = f)]` or `#[on]`. `derived()` registers them under their names, and what has no mark stays out of reach. The builder's own `model`, `bind` and `on` take closures instead, and both can be used together.

Edits write back while drawing; click handlers run after the traversal and see those edits. All ECML demos share the state below, so the name you type appears in every demo.

## In Rust

```rust
use egui_component::ecml;

#[derive(Default, ecml::Bind)]
struct State {
    // Readable and writable: e-model, interpolation, :disabled.
    #[model]
    name: String,
    // Read-only.
    #[bind]
    count: i32,
    #[model]
    enabled: bool,
}

#[ecml::bind]
impl State {
    // Calculations.
    #[bind]
    fn can_increment(&self) -> bool {
        self.enabled && self.count < 10
    }
    // Handlers for @click.
    #[on]
    fn increment(&mut self) {
        self.count += 1;
    }
    #[on]
    fn reset(&mut self) {
        self.count = 0;
    }
}

let view = ecml::View::<State>::builder()
    .derived()
    .load(ecml::source!("ui/counter.ecml"))?;
```
