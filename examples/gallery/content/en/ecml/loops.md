---
title: Lists with e-for
description: Repeat an element for each row of a list that Rust registers.
---

<x-ecml of="todos" />

## Usage

`e-for="todo in todos"` repeats an element once per row of a list that Rust registers, and is allowed on any element except the root. Mark a field `#[list]` and the row's identifying field `#[key]`; `filter` picks the rows to show. Methods marked on the row's type act on the row itself; a handler that changes more, such as one removing the row, goes on the state as `#[on("todos.remove")]` and receives the row's key. To sort rows, or gather them from several fields, mark a method that returns an iterator instead, and say how to find a row to write to: `#[list(find = Self::find_todo)]`. The builder's `.list` takes the same as closures. Rows are identified by their key rather than by position, so focus and edits follow a row when rows are added, removed or reordered.

Inside the loop, `todo.name` reaches only the row's own registrations, and row events are written `@click="todo.remove"`; the handler receives that row's key. Model edits inside a loop are applied when the loop finishes, so later controls in the same row show the new value on the next pass. Only the first row with each key is shown, and duplicates are reported.

Lists can also nest; see [Nested lists](nested-loops.md). Give the `e-for` element an explicit `id` so focus inside rows survives template edits.

## In Rust

```rust
#[derive(ecml::Bind)]
struct State {
    #[list(filter = Self::shows)]
    todos: Vec<Todo>,
    #[model]
    hide_done: bool,
}

#[ecml::bind]
impl State {
    // Rust decides which rows to show.
    fn shows(&self, todo: &Todo) -> bool {
        !(self.hide_done && todo.done)
    }
    // `todo.remove` in the template; it receives the row's key.
    #[on("todos.remove")]
    fn remove(&mut self, id: &u32) {
        self.todos.retain(|t| t.id != *id);
    }
}

#[derive(ecml::Bind)]
struct Todo {
    #[key]
    id: u32,
    #[model]
    title: String,
    #[model]
    done: bool,
}

ecml::View::<State>::derived()

// The same list by hand: the rows to show, a lookup by key, the key, and the row.
ecml::View::<State>::builder().list(
    "todos",
    |s| Box::new(s.todos.iter().filter(move |t| s.shows(t))),
    |s, id| s.todos.iter_mut().find(|t| t.id == *id),
    |t| t.id,
    |row| {
        row.model("done", |t| t.done, |t, value| t.done = value)
            .model("title", |t| t.title.clone(), |t, value| t.title = value)
            .on("remove", |s, id| s.todos.retain(|t| t.id != *id))
    },
)
```
