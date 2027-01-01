---
title: Toast
description: Short notices that float over the app and leave on their own, queued from anywhere with the context.
---

A toast tells the user something happened without stopping them: a save went through, a file failed to upload. Toasts live in the `egui::Context`, so any code with a context can queue one, including a background task holding a clone of it.

<x-demo of="Component::Toast" />

## Draw the toasts

Call `toast::draw` once per frame, after your panels, so the toasts float above them:

```rust
use egui_component::toast;

fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    // ...panels and components
    toast::draw(ui.ctx());
}
```

## Show a toast

`Toast::new` takes a kind (`Info`, `Success`, `Warning` or `Error`), which picks the icon, and the message. `show` queues it and returns its id:

```rust
use egui_component::toast::{Toast, ToastKind};

Toast::new(ToastKind::Success, "Changes saved").show(ui.ctx());
```

## How long it stays

A toast stays 3 seconds by default, and the timer pauses while the pointer is over it or it holds focus. `.duration(None)` keeps it until you remove it with `toast::dismiss`:

```rust
use std::time::Duration;

let id = Toast::new(ToastKind::Info, "Uploading…").duration(None).show(ui.ctx());
// Later, when the upload ends:
toast::dismiss(ui.ctx(), id);
```

## Your own content

`.content` draws any UI in place of the message, such as a progress bar. The message is still what screen readers announce, so give one that names the toast:

```rust
Toast::new(ToastKind::Info, "Upload progress")
    .content(move |ui| {
        ui.add(Progress::new(Some(0.4)));
    })
    .show(ui.ctx());
```

A toast is drawn again only while it moves and when its time is up. When something in your content changes, such as the progress of a download, call `ctx.request_repaint()`, as for any egui UI.

## Position

Toasts stack in the bottom right corner by default. `toast::set_position` moves them for the whole context:

```rust
toast::set_position(ui.ctx(), ToastPosition::TopCenter);
```

<x-api of="toast" />
