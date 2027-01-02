---
title: Rust widgets
description: Draw any egui code as a tag, with props and slots of its own.
---

<x-ecml of="widgets" />

## Usage

A Rust widget is egui code that a template draws as a tag. It covers anything ECML has no tag for yet. Mark a function of the state's `#[ecml::bind]` block `#[widget]`, or register a closure with `.widget("volume", |w| w.show(|ui, cx| ...))`, and write `<x-volume />` in a template. A row widget, marked `#[widget("todos.badge")]`, is written `<x-todo.badge>` inside the loop, and its function gets `cx.row()` and `cx.key()`.

The function draws into the `Ui` at the tag's position and returns the `Response`, which `@click`, `@double_click`, `@secondary_click`, a wrapping [tooltip](tooltip.md) and `View::response` use. `disabled` wraps the whole widget. `cx.state()` only reads state: queue changes with `cx.update(|s| ...)`, which runs after the traversal with the handlers, once per frame.

The parameters after `cx` are the widget's `props`, such as `max: f32`; an `Option<T>` prop may be left out or set to `none`. An `egui::Color32` prop takes a `$theme` color and reads as that color in the current theme. By hand, declare one with `.prop::<f32>("max")` and read it with `cx.prop::<f32>("max")`.

To change the caller's data, mark a parameter `#[model] value: i32` (by hand, `.model::<i32>("value")`) and write it with `cx.set("value", n)`, or list `handlers(on_change: fn())` in the mark (by hand, `.handler::<fn()>("on_change")`) and run it with `cx.call("on_change")`; an `Option<fn()>` may be left out or set to `none`, and `cx.has_handler(...)` says whether it was passed; the template passes names, as with a component's `&mut` and `fn()` `props`: `:value="count"` `:on_change="save"`.

Declare `slots` with `#[widget(slots("default", "header"))]` or `.slots(["default", "header"])` and draw them with `cx.slot("header", ui)`, and ask `cx.has_slot("header")` whether one is filled: the caller fills them as it fills a component's `slots`, and the content keeps the caller's names and ids.

Used as the control of a `<field validate="...">`, `cx.invalid()` is `true` while the field shows its error, so the widget can draw itself invalid. `cx.id()` is an `id` for the tag, stable across frames and per row, for egui state the widget keeps. Tags, `props` and `slots` are checked when the template loads; reading a prop with another type, or drawing a slot twice, panics.

## In Rust

```rust
#[ecml::bind]
impl State {
    // A leaf widget: Rust draws an egui Slider and returns its Response.
    #[widget]
    fn volume(ui: &mut egui::Ui, cx: &mut ecml::Cx<State>) -> egui::Response {
        // State is read-only here; changes are queued with cx.update.
        let mut volume = cx.state().volume;
        let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false));
        if response.changed() {
            cx.update(move |s| s.volume = volume);
        }
        response
    }
    // A container: Rust draws the frame and places the template's slot content.
    // `title` is a prop.
    #[widget(slots("default"))]
    fn group(
        ui: &mut egui::Ui,
        cx: &mut ecml::Cx<State>,
        title: Option<String>,
    ) -> egui::Response {
        egui::Frame::group(ui.style())
            .show(ui, |ui| {
                if let Some(title) = title {
                    ui.strong(title);
                }
                cx.slot("default", ui);
            })
            .response
    }
    // A row widget: <x-todo.badge> inside e-for.
    #[widget("todos.badge")]
    fn badge(ui: &mut egui::Ui, cx: &mut ecml::RowCx<State, Todo, u32>) -> egui::Response {
        ui.label(&cx.row().title)
    }
}

// The same by hand, on the builder.
.widget("group", |w| {
    w.prop::<Option<String>>("title")
        .slots(["default"])
        .show(|ui, cx| {
            let title = cx.prop::<Option<String>>("title");
            // ...
        })
})
```
