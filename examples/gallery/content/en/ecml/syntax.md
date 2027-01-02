---
title: Syntax rules
description: The rules every template follows: one root, quoted values, closed tags.
---

## Usage

A template has exactly one root element. Attribute values are always quoted, except the bare `e-else` and `bool` shorthand, and elements are closed with a closing tag or />. Component tags match their Rust module names, such as `text_edit`, and layout, template and slot are built in. Before the root come only comments, import lines and define blocks (see [Components](components.md)).

Directives use `e-`, dynamic attributes use a colon and events use @. Structured attributes use dotted paths such as `item_spacing.x`. Comments are allowed inside elements, and the entities amp, lt, gt, quot and apos are supported. Unknown tags, attributes or names and type mismatches are errors, never silently ignored. Templates are limited to 256 KiB and 64 levels.

A `bool` attribute may be written without a value, as in `<button disabled>`, which means `disabled="true"`.

## Example

```ecml
<layout item_spacing.y="8.0">
    <!-- one root, quoted values, closed tags -->
    <text variant="heading">Title</text>
    <text_edit id="name" e-model="name" />
    <button :disabled="!can_save" @click="save">Save &amp; close</button>
</layout>
```
