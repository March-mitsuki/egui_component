---
title: Bind state and handle events
description: Rust registers values, models and handlers; a template reaches only what is registered.
---

<x-ecml of="counter" />

## Usage

`model` exposes a readable and writable value: its getter returns the value, cloning a field or computing one, and its setter receives an owned value. A computed model such as "all done" can set every row in its setter. `bind` exposes a read-only value or calculation. `on` registers a synchronous handler receiving the state.

Supported value types are `String`, `bool`, `i32`, `i64` and icons (`egui::ImageSource`, such as `icon::lucide::HEART`), which button's `:icon_left` uses. `true` and `false` are reserved for literals and cannot be registered. Templates reach nothing that is not registered, and calculations belong in `bind` getters rather than template expressions.

Edits write back while drawing; click handlers run after the traversal and see those edits. All ECML demos share the state below, so the name you type appears in every demo.

## In Rust

```rust
use egui_component::ecml;

#[derive(Default)]
struct State {
    name: String,
    count: i32,
    enabled: bool,
}

let view = ecml::View::<State>::builder()
    // Readable and writable: e-model, interpolation, :disabled.
    .model("name", |s| s.name.clone(), |s, value| s.name = value)
    .model("enabled", |s| s.enabled, |s, value| s.enabled = value)
    // Read-only values and calculations.
    .bind("count", |s| s.count)
    .bind("can_increment", |s| s.enabled && s.count < 10)
    // Handlers for @click.
    .on("increment", |s| s.count += 1)
    .on("reset", |s| s.count = 0)
    .load(ecml::source!("ui/counter.ecml"))?;
```
