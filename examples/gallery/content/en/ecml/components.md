---
title: Components
description: Split a template into files: define props and import them where they are used.
---

<x-ecml of="components" />

## Usage

A file can draw another file as a tag. Before its root element, write one import per line, without a semicolon: `import TodoItem from "./todo_item.ecml"`. The path is relative to the importing file and starts with `./` or ../. The name is yours to choose: any tag name that is not built in, used as `<TodoItem />`. The tag draws the imported file's single root.

Every file sees the bindings, handlers and lists registered in Rust, while loop aliases and ids stay in the file that writes them. A component declares what it takes with a `define Props` block whose entries, in braces, are name: Type, optionally followed by = default, separated by commas, and a trailing comma is optional.

Types are written out, as in Rust: `String`, `bool`, `i8`, `u8`, `i32`, `i64`, `u64`, `f32`, icon, `Color` (a scale such as `$theme.colors.red`, as button's `color` takes), `Color32` (one `color` such as `$theme.colors.gray.l7`), `&mut T` for a value the component edits with `e-model`, `fn()` for a handler, `Validator` for a validator used as `<field validate="rule">`, `Row<todos>` for one row of a list and `List<todos>` for a whole list.

`Option<T>` (`String`, a number, icon, `fn()` or `Validator`) may be left out or passed `none`, and goes only where an optional attribute would: an unset `Option<fn()>` on `@click` draws no handler, and an unset `Option<Validator>` leaves its field unvalidated.

A Rust enum works as a type too, written Status and `Status::Published` as in Rust: derive `ecml::Enum` for it and register it with `.enum_type::<Status>()`; enums compare with `==` and `!=` and never show as text.

A file with no root element is a type file, holding `define type Name { ... }` blocks of `props`; other files import them with `import type { Name } from "./types.ecml"`, a package's enums with `import type { Tone } from "egcpkg_badge"`, rename with as, and spread a type into their `props` with `define Props { ..Name, extra: bool }`.

Defaults are literals, and `props` without one must be passed. Pass a constant as `title="Settings"` (interpolation works too) and anything else with a colon, as in `:done="todo.done"`, `:on_remove="todo.remove"` or `:todo="todo"`. `Props` are aliases, not copies: a `&mut` prop writes back to the caller's model, a `fn()` prop runs the caller's handler, and a Row prop is the caller's row.

A prop shadows a registered name it shares. Types are checked exactly, both where the caller passes a prop and where the component uses it. Ids inside an instance belong to it, so two instances never clash. With an `id` on the tag, `View::response` reads the instance's root as "item" and an element inside it as "`item.label`".

Imports may form cycles, as in TypeScript, because each file is read once, but a component may not draw itself, directly or through others. `ecml::source!` embeds every imported file in release and WASM builds, and native debug builds reload any of them when it is saved. Inline sources add the files they import with `Source::with_import`.

## The imported file

```ecml
<!-- todo_item.ecml: drawn by <TodoItem>. Props are typed, and aliases: todo is the
     caller's row, so e-model and todo.remove act on that row. -->
define Props {
    todo: Row<todos>,
    tint: Color = $theme.colors.red,
}
<layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
    <checkbox e-model="todo.done" aria_label="{{ todo.title }}" />
    <text :strikethrough="todo.done">{{ todo.title }}</text>
    <button size="xs" variant="ghost" :color="tint" @click="todo.remove">Delete</button>
</layout>
```
