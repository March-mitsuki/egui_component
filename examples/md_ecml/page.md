---
title: Markdown with ECML
import Counter from "./demos/counter.ecml"
---

# Markdown with ECML

This page is a plain `.md` file. GitHub shows it as Markdown; this window draws it
with **egui_component**, and runs the ECML elements in it against the Rust state the
View was built with. Run it in debug and edit `examples/md_ecml/page.md`: the page
reloads when you save, and the count stays.

## An element between paragraphs

An element that starts a line is ECML. It uses the names the builder registered:

<layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
  <button @click="increment">Add one</button>
  <text>Clicked {{ count }} times</text>
</layout>

## Imported components

The front matter imports `./demos/counter.ecml`, a component file next to this one:

<Counter label="From a component" />

## Previews

An `ecml preview` code block shows its code, and draws it underneath:

```ecml preview
<checkbox e-model="enabled">Enabled</checkbox>
```

A plain `ecml` block is only code:

```ecml
<button @click="increment">Not drawn</button>
```

## Included files

A code block with `file=` shows a file, relative to this one, read the same way:

```rust file=demos/state.rs
```

## Mapped elements

Every heading on this page is drawn by `demos/heading.ecml`, which the builder
maps to `ElementKind::Heading` with `markdown_element`; it marks the `##` ones,
from its `level` prop. The file stays plain Markdown.
