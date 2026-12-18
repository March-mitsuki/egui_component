---
title: ECML
description: Describe the UI in templates that reload while the app runs, and keep the state in Rust.
---

ECML, the egui_component Markup Language, describes a UI in a template, with this library's components as its tags. Rust keeps the state and handles what the user does, and a `View` draws the template into any egui `Ui`.

```ecml
<layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
    <text_edit id="name" e-model="name" placeholder="Your name" />
    <button :disabled="!can_save" @click="save">Save</button>
</layout>
```

## Why use it

In egui every change to the UI is a change to Rust code, so it needs a compile and a restart, and the app loses its state. With ECML you edit and save a template, and the running app shows the change in the next frame, with its state still in place.

- **Rust stays in charge.** A template reaches only the values, handlers and lists that Rust registers, and has no scripting.
- **Tags are the components.** Attributes are the builder methods of each component and the fields of its style struct, such as `ButtonStyle`.
- **Errors are clear.** A mistake reports its file, line and column, and the last valid UI stays on screen.

> [!WARNING]
> ECML is at an early stage, and its syntax and API can still change between versions.

<x-actions primary="Get started" primary_href="../ecml/quick-start.md" secondary="Learn more" secondary_href="../ecml/introduction.md" />
