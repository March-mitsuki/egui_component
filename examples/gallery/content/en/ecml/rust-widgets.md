---
title: Rust widgets
description: Draw any egui code as a tag, with props and slots of its own.
---

<x-ecml of="widgets" />

## Usage

A Rust widget is egui code that a template draws as a tag. It covers anything ECML has no tag for yet. Register it with `.widget("volume", |w| w.show(|ui, cx| ...))` and write `<x-volume />` in a template; a row widget registered on a list's rows is written `<x-todo.badge>` inside the loop, and its function gets `cx.row()` and `cx.key()`.

The function draws into the `Ui` at the tag's position and returns the `Response`, which `@click`, `@double_click`, `@secondary_click`, a wrapping [tooltip](tooltip.md) and `View::response` use. `disabled` wraps the whole widget. `cx.state()` only reads state: queue changes with `cx.update(|s| ...)`, which runs after the traversal with the handlers, once per frame.

Declare `props` with `.prop::<f32>("max")` and read them with `cx.prop::<f32>("max")`; an `Option<T>` prop may be left out or set to `none`.

To change the caller's data, declare `.model::<i32>("value")` and write it with `cx.set("value", n)`, or `.handler::<fn()>("on_change")` and run it with `cx.call("on_change")`; a `.handler::<Option<fn()>>(...)` may be left out or set to `none`, and `cx.has_handler(...)` says whether it was passed; the template passes names, as with a component's `&mut` and `fn()` `props`: `:value="count"` `:on_change="save"`.

Declare `slots` with `.slots(["default", "header"])` and draw them with `cx.slot("header", ui)`, and ask `cx.has_slot("header")` whether one is filled: the caller fills them as it fills a component's `slots`, and the content keeps the caller's names and ids.

Used as the control of a `<field validate="...">`, `cx.invalid()` is `true` while the field shows its error, so the widget can draw itself invalid. `cx.id()` is an `id` for the tag, stable across frames and per row, for egui state the widget keeps. Tags, `props` and `slots` are checked when the template loads; reading a prop with another type, or drawing a slot twice, panics.

## In Rust

```rust
// A leaf widget: Rust draws an egui Slider and returns its Response.
.widget("volume", |w| {
    w.show(|ui, cx| {
        // State is read-only here; changes are queued with cx.update.
        let mut volume = cx.state().volume;
        let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false));
        if response.changed() {
            cx.update(move |s| s.volume = volume);
        }
        response
    })
})
// A container: Rust draws the frame and places the template's slot content.
.widget("group", |w| {
    w.prop::<Option<String>>("title")
        .slots(["default"])
        .show(|ui, cx| {
            egui::Frame::group(ui.style())
                .show(ui, |ui| {
                    if let Some(title) = cx.prop::<Option<String>>("title") {
                        ui.strong(title);
                    }
                    cx.slot("default", ui);
                })
                .response
        })
})
```
