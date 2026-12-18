# ECML todo app

A TodoMVC-style list built with ECML: add todos with Enter, edit them, complete
and delete them, filter by All / Active / Completed, mark all as complete, and clear completed ones.
It is the acceptance example for ECML lists, conditionals, text input events and
components.

```sh
cargo run --features ecml --example ecml_todo_app
```

The app reads [Noto Sans CJK](../assets/NotoSansCJK-VF.otf.ttc), a variable
collection, as its default font, so headings are bold and Chinese, Japanese and
Korean text all display. It uses the Simplified Chinese face; `load_fonts` in
[main.rs](main.rs) lists the other regions' faces. Without the file it falls back
to egui's fonts.

Edit any of the `.ecml` files while the app runs; the todos you entered survive the
reload. [todos.ecml](todos.ecml) is the root and imports three components:
[panel.ecml](panel.ecml), the bordered panel, which draws its caller's content
through a `<slot />`; [todo_row.ecml](todo_row.ecml), one todo, which takes the
row as a typed prop (`define Props { todo: Row<todos> }`, passed as
`<TodoRow e-for="todo in todos" :todo="todo" />`); and
[empty_state.ecml](empty_state.ecml). Props are aliases of the caller's row, so
`e-model="todo.done"` and `@click="todo.remove"` inside the row act on it.
`ecml::source!` embeds all four files in release builds. [main.rs](main.rs) holds
the state and every registration:

- `.list("todos", read, find, key, rows)` exposes the todos to
  `e-for="todo in todos"`. `read` applies the current filter, so the template has
  no filtering logic. Rows are identified by `id`: editing one title keeps its
  focus when other rows are added, removed or completed.
- Inside the loop, `todo.done` and `todo.draft` are row models, `todo.title` and
  `todo.editing` are row bindings, and `todo.edit`, `todo.save`, `todo.cancel` and
  `todo.remove` are row handlers that receive the row's id.
- "Mark all as complete" is a checkbox on a computed model: `all_done` reads
  whether every todo is done, and its setter sets every todo to the new value.
  `:indeterminate="some_done"` shows the mixed state while only some are done;
  clicking it then completes the rest. It sits on the filter's row, and
  `inner_margin.left` on its frame lines it up with the rows' checkboxes.
- The entry field has `autofocus="true"` and `@submit="add"`: it is focused on
  start and keeps focus after Enter. Edit swaps the title for a field with
  `autofocus`, `@submit` and `@blur` saving (an empty title deletes the todo) and
  `@cancel` restoring it on Escape. As in TodoMVC, double-clicking a title starts
  editing (`@double_click="todo.edit"`); an Edit button does the same from the
  keyboard. While a todo is edited, only its field is shown.
- Each row's root is a `<frame id="todo">` whose fill follows the pointer. Ids
  are per instance, so every row has its own `todo`: `:fill="$contains_pointer.todo && !todo.editing ? $theme.colors.bg.accent : $theme.colors.bg.subtle"`.
- The row's Edit and Delete are `icon_button`s, each wrapped in a `<tooltip>`. They show only
  while the pointer is over the row, or while keyboard focus is in it:
  `:visible="$contains_pointer.todo || $contains_focus.todo"` on their layout.
  Tabbing onto a row's checkbox shows them, so the next Tab reaches them.
  `visible` keeps their space so the row does not shift.
- Each row's checkbox, Edit and Delete have `aria_label`s naming the todo, such as
  "Delete Buy milk", so a screen reader can tell the rows apart.
- `<template e-if="has_todos">` hides the mark-all checkbox, filter, list and footer while there are
  no todos, and its `e-else` shows an empty state with an `icon`.
  `e-if="any_done"` shows "Clear completed" only when something is done.
- The filter is a `segmented_control` on a `String` model. Its choices show
  counts (`<choice value="active">Active {{ remaining }}</choice>`); Rust maps
  the value to its `Filter` enum. A `frame` draws the track around it.
- A `progress` bar shows the share of todos done: Rust computes `done_ratio`, and
  the header text `summary` ("2 left · 3 done").
- Styling follows state with `:` expressions: a done todo is gray and struck
  through (`:color="todo.done ? $theme.colors.gray.l7 : $theme.colors.fg.base"`
  and `:strikethrough="todo.done"`).
- The layout is all in the `.ecml` files: an outer `<layout cross_align="center">` centers a
  column capped by `max_width="528.0"`, the `Panel` component's `frame` draws the panel, and
  `<layout main_dir="right_to_left">` pushes the theme button, the filter, the row
  actions and "Clear completed" to the end of their rows. In the entry row it
  draws Add first, and the field takes the rest of the width. A `right_to_left` group is drawn, and
  tabbed through, from right to left, so a row's Delete comes before its Edit in
  Tab order. Edit the layout while the app runs to try other arrangements.
- The window scrolls because the host wraps `View::show` in an egui `ScrollArea`;
  ECML layouts do not scroll by themselves.
- The theme button flips `dark` (`@click="toggle_dark"`); its icon, `aria_label`
  and tooltip follow it with `:icon="dark ? sun : moon"`. The template cannot
  replace the theme; the host reads `dark` each frame, passes the light or dark
  `Theme` to `View::show`, and updates egui's visuals to match. See
  [Switch between light and dark themes](../ecml_hello_world/README.md#switch-between-light-and-dark-themes).

Persistence and URL routing from the TodoMVC spec are left out on purpose. Both
live in the app, not the template: saving is `serde` on the state plus eframe's
`App::save`, and routing would only sync the URL hash with the filter.
Neither would show anything new about ECML.

`cargo test --features ecml --example ecml_todo_app` drives the template through
adding, filtering and clearing todos. For integration, hot reload and
troubleshooting, see the [ECML user guide](../ecml_hello_world/README.md); for the
syntax, see the gallery's ECML pages.
