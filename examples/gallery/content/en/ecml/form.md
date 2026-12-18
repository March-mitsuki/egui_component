---
title: form
description: Fields that validate together and submit once they are valid.
---

<x-ecml of="form" />

## Usage

`form` validates its fields with the Rust form module.

The state is the draft: controls write it through `e-model` as usual, and `<field validate="name">` names a validator registered in Rust with `.validator(name, |state| ...)`, or a row's with `alias.name` inside a loop; a component receives one as a `Validator` prop, passed as `:rule="name"`, so an input component takes part in its caller's form.

A validator returns `Err` with the message to show; it reads the whole state, so it can compare two fields. A field shows its error, and its `text_edit` or select is drawn invalid, after it loses focus or after a submit attempt.

`@click="$submit"` (or any handler attribute) inside the form validates every field, and `@submit` runs once all of them pass; Enter in a single-line field submits too, unless `submit_on_enter` is `false`. `$reset` forgets the attempt and runs `@reset`, where Rust restores the draft. Outside the form, such as in a dialog's footer, a button names the form: `$submit.<id>` and `$reset.<id>`.

Forms cannot be nested.

<x-attrs of="form" />
