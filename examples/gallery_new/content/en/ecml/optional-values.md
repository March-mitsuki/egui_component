---
title: Optional values
description: A binding that returns None leaves an optional attribute unset.
---

<x-ecml of="optional" />

## Usage

`Some` attributes are optional in Rust as well: button's `icon_left`, `icon_right`, `width` and `tooltip`, the controls' `aria_label`, `text_edit's` `placeholder` and `width`, and progress's value. In a `:attribute` these also take `none`, a reserved word that leaves the attribute unset as if it were not written, as in `:icon_left="loading ? none : save_icon"`.

The constant `tooltip="none"` is still the text "`none`". A `.bind` getter may return an `Option` of any value type; `None` leaves the attribute unset too. Optional attributes accept `Option` bindings, and a plain value is used as `Some`.

Required attributes, text interpolation and conditions such as `e-if` reject `Option` bindings: what to show without a value, or whether it counts as `true`, is decided in the Rust getter. A writable `Option<String>` model is accepted only by select's `e-model`.

## In Rust

```rust
rs
```
