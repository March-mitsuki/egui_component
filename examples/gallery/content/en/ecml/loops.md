---
title: Lists with e-for
description: Repeat an element for each row of a list that Rust registers.
---

<x-ecml of="todos" />

## Usage

`e-for="todo in todos"` repeats an element once per row of a list registered with `.list` in Rust, and is allowed on any element except the root. The read accessor returns an iterator, so filtering and sorting stay in Rust. Rows are identified by a key from Rust rather than by position, so focus and edits follow a row when rows are added, removed or reordered.

Inside the loop, `todo.name` reaches only the row's own registrations, and row events are written `@click="todo.remove"`; the handler receives that row's key. Model edits inside a loop are applied when the loop finishes, so later controls in the same row show the new value on the next pass. Only the first row with each key is shown, and duplicates are reported.

Lists can also nest; see [Nested lists](nested-loops.md). Give the `e-for` element an explicit `id` so focus inside rows survives template edits.

## In Rust

```rust
// Rust decides which rows to show and in what order; rows are found by key.
.list(
    "todos",
    |s| Box::new(s.todos.iter().filter(move |t| !(s.hide_done && t.done))),
    |s, id| s.todos.iter_mut().find(|t| t.id == *id),
    |t| t.id,
    |row| {
        row.model("done", |t| t.done, |t, value| t.done = value)
            .model("title", |t| t.title.clone(), |t, value| t.title = value)
            .on("remove", |s, id| s.todos.retain(|t| t.id != *id))
    },
)
```
