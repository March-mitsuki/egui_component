---
title: Nested lists
description: A row can register a list of its own, for lists inside lists.
---

<x-ecml of="projects" />

## Usage

Lists can nest without reflection. A row registers a child list with `.list` on its row builder, and `e-for="task in project.tasks"` resolves `project.tasks` to that registration, just as `project.name` resolves to a row binding. The child read accessor receives the parent row, and its lookup searches the mutable parent row, so writes are located level by level.

Row handlers of child rows receive the key path, here (project name, task `id`). Inner loops can still use outer aliases, and an inner alias must differ from outer ones. Writes anywhere inside the outermost loop are applied when it finishes, and duplicate keys are checked within one parent row.

## In Rust

```rust
rs
```
