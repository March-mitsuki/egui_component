# ECML 7GUIs

[7GUIs](https://eugenkiss.github.io/7guis/) is a benchmark of seven small GUI
tasks, each testing a different challenge in GUI programming. This example builds
tasks 1 to 6 with ECML; it is the acceptance example for forms, validators,
dialogs and Rust widgets. Cells (task 7, a spreadsheet) is left out for now.

```sh
cargo run --features ecml --example ecml_7guis
```

[guis.ecml](guis.ecml) is the root: a `segmented_control` picks the task, and an
`e-if` chain draws one task component inside [panel.ecml](panel.ecml). Each
instance has an id, which prefixes the ids inside it, so tests reach the Counter's
button as `View::response("counter.increment")`. [main.rs](main.rs) holds the
state and every registration; every file sees the same names. Edit any `.ecml`
file while the app runs; the state survives the reload.

1. **Counter** ([counter.ecml](counter.ecml)): a `read_only` text_edit shows the
   count, and the button's `@click` increments it. A read-only field still needs a
   model; its setter ignores writes.
2. **Temperature Converter** ([temperature.ecml](temperature.ecml)): the two
   fields are plain models whose setters rewrite the other field when the text
   is a number, so the data flows both ways without a loop. Text that is not a
   number keeps the other field as it is and is marked with
   `:is_invalid="celsius_invalid"`.
3. **Flight Booker** ([flight_booker.ecml](flight_booker.ecml)): a `<form>` with
   `@submit="book"` and `@reset`. A `select` picks one-way or return; the return
   date is `:disabled` for a one-way flight. Each date is a
   `<field validate="...">` whose validator, registered with
   `.validator(name, |s| -> Result<(), String>)`, checks `dd.mm.yyyy` and that the
   return is not before departure. A field shows its error below it after losing
   focus or after a booking attempt; 7GUIs also wants a bad date red while it is
   typed, which `:is_invalid` does at once, OR-ed with the form's own state.
   Book is `@click="$submit"` and disabled while a date is wrong; Enter in a
   field submits as well. The booking is confirmed in a `<dialog>`.
4. **Timer** ([timer.ecml](timer.ecml)): the host advances the elapsed time in
   `App::ui` from egui's input time and requests a repaint while it runs; the
   template only shows it with a `progress` bar and text. The `slider` writes the
   duration, and the elapsed time never passes it. Reset is an ordinary handler.
5. **CRUD** ([crud.ecml](crud.ecml)): `.list("people", ...)` filters by surname
   prefix in Rust, and the rows are drawn in a `scroll_area`. Clicking a name
   (`@click="person.select"` on text) selects it and copies it into the fields;
   the selected row's `frame` changes its `:fill`. Update and Delete act only on a
   selection the filter still shows.
6. **Circle Drawer** ([circle_drawer.ecml](circle_drawer.ecml)): the canvas is a
   Rust widget, `<x-canvas>`, since it paints with egui and hit-tests the pointer.
   It reads the state with `cx.state()` and changes it with `cx.update`: a click
   on empty space adds a circle, and right-clicking a circle opens egui's context
   menu, whose "Adjust diameter…" opens the ECML `<dialog>`. Its `slider` changes
   the diameter live through a model, and closing the dialog records the change as
   one undo step. Undo and Redo are ECML buttons over snapshot stacks in Rust.
   `@secondary_click` exists on `x-` tags, but its handler has no position, so
   the right-click logic stays in the widget.

`cargo test --features ecml --example ecml_7guis` drives each task through the
template. For integration, hot reload and troubleshooting, see the
[ECML user guide](../ecml_hello_world/README.md).
