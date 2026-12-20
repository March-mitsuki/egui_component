---
title: Form
description: Fields that validate as the user types, with submit, reset and errors that screen readers announce.
---

A form keeps track of which fields were touched and whether a submit was tried, and tells you when every field passes. Your data stays where it is: the form borrows each value while its field draws, like any egui widget.

<x-demo of="Component::Form" />

## Fields

`Form::show` draws the form's content, like `egui::Frame::show`. Its closure gets a `FormUi`, where `field` registers each value under a key unique in the form. A field is a builder: `validate` checks the value, and `show` draws the control:

```rust
use egui_component::components::text_edit::TextEdit;
use egui_component::form::Form;

let result = Form::new("profile").show(ui, |form, ui| {
    form.field("name", &mut self.name)
        .validate(|name| {
            if name.trim().is_empty() {
                Err("Enter your name".into())
            } else {
                Ok(())
            }
        })
        .show(ui, |ui, name, invalid| {
            ui.add(TextEdit::singleline(name).invalid(invalid))
        });
});
```

The closure of `show` gets the value and whether the field shows its error, so the control can draw its invalid border. A field without `validate` always passes. Fields that are not drawn in a frame, such as one behind an `if`, take no part in validation.

## Submit and reset

Call `form.request_submit()` from any button, and `form.request_reset()` to start over. Pressing Enter in a single-line field submits too, unless `Form::submit_on_enter(false)` turns that off. `show` returns what happened in this frame:

```rust
if ui.add(Button::new("Save")).clicked() {
    form.request_submit();
}
// After Form::show:
if result.submitted {
    save(&self.name);
}
if result.reset_requested {
    self.name.clear();
}
```

`submitted` is true only when every field passed. A reset clears the form's own state, and you reset your data, since the form never owns it. `changed`, `valid` and `errors` tell you more about the frame.

## Errors

A field shows its error once it loses focus, or once a submit is tried, so the user is not told off while still typing. The message is small text in the theme's red under the control; `.error_ui(|ui, error| ..)` draws it your way. Screen readers hear the error with the field, as with `aria-invalid` and `aria-describedby` on the web.

## Submit from outside

A button outside the form's content, such as in a dialog's footer, can submit or reset it by id; the form handles the request the next time it is drawn:

```rust
let id = Form::new("profile").id(ui);
// ...
Form::request_submit(ui.ctx(), id);
```

The form keeps its state in egui's memory. To hold it yourself, pass a `FormState` with `.state(&mut self.form_state)` and call `request_submit` and `reset` on it.

## Numbers

`form::Number<T>` keeps a number as the text the user typed, so a field can show "Enter a number" while the text does not parse. `value()` parses it, and `raw_mut()` is the `String` to edit.

## In ECML

ECML's `<form>` and `<field validate="...">` are built on the same system; see the [form tag](../ecml/form.md).
