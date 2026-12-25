---
title: Introduction
description: What ECML is, why it exists, how it is designed, and where it is going.
---

<x-ecml of="todos" />

## What ECML is

ECML, the egui_component Markup Language, describes a UI in a template: which components it shows, how they are laid out, and their text and styles. Rust keeps the state and decides what happens when the user acts. A `View` reads the template once and draws it into any egui `Ui` every frame, with this library's components. The list above is one template; edit it and the preview follows.

## Why it exists

In egui, the UI is Rust code. Moving a button, changing a margin or rewording a label means compiling and starting the app again, and the app loses its state on the way. In a large app that turns every small visual change into a wait.

ECML moves the parts that change often into files that reload while the app runs. You edit and save a template, and the window shows the change in the next frame, with your data, open dialogs and typed text still in place. Rust handlers, registrations and new components still need a compile.

## How it is designed

- **Templates describe, Rust decides.** A template reaches only the names Rust registers: values with `bind`, editable values with `model`, handlers with `on` and lists with `list`. It cannot read other fields or call functions by name, and it has no scripting, so your logic stays in typed Rust.
- **Familiar syntax.** Values go in `{{ }}`, `e-if` and `e-for` add conditions and loops, `:attr` binds an attribute, `@click` calls a handler and `e-model` binds an input, as in Vue. It is not HTML, XML or Vue, and it has no CSS.
- **Tags are the components.** `<text_edit>` is `components::text_edit`, and its attributes are the builder methods of `TextEdit` and the fields of `TextEditStyle`. What you know from the Rust API carries over.
- **Mistakes are loud.** An unknown tag, attribute or name, or a value of the wrong type, is an error with its file, line and column. The last valid UI stays on screen while you fix it.
- **Any host.** ECML draws into an `egui::Ui` and never changes egui's global style, so it fits eframe, a custom integration or one panel of an existing app.
- **Cheap at run time.** Templates are parsed when they load, not every frame, and names are resolved once. Release and Web builds embed the templates in the binary.

## Where it is going

The goal is the loop that web developers take for granted, edit, save and see, for native egui apps, without giving up Rust's types. Templates can already be split into components with `import` and `define`, shared as [packages](../packages/introduction.md), and mixed with Rust widgets of your own. Markdown pages can hold ECML too: the pages of this site are Markdown files with ECML in them.

## Current status

> [!WARNING]
> ECML is at an early stage. Its syntax and its Rust API can still change between versions, and not every component has a tag yet. Use it where fast changes to the UI matter, and expect to update your templates when you upgrade. Problems and ideas are welcome on [GitHub](https://github.com/March-mitsuki/egui_component/issues).

Start with the [quick start](quick-start.md), or read the [syntax](syntax.md) first.
