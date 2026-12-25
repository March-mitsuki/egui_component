---
title: Packages
description: Add larger components from separate crates, for Rust and for ECML, and publish your own.
---

A package is a crate that adds components to egui_component. The main crate keeps to the parts almost every app needs. What only some apps need, such as drag and drop or a chat, comes as a package, so you compile only what you use.

```rust
use egcpkg_grid_layout::{GridItem, GridLayout};

GridLayout::new(Id::unique("panels"), &mut state.layout).show(ui, |ui| {
    GridItem::new("cpu").show(ui, |ui| ui.add(Text::new("CPU")));
    GridItem::new("log").show(ui, |ui| ui.add(Text::new("Log")));
});
```

Drag a panel, or pull its bottom right corner:

<x-package of="grid_layout" />

## Why use them

- **They are ordinary crates.** `cargo add` installs one, and Cargo takes care of versions.
- **They work from Rust and from ECML.** Use the Rust API alone, or write the same components as tags in a template.
- **They fit together.** A package works with your own widgets, with other packages and with other egui libraries in the same window.

This repository has three official packages: [Drag and Drop](../packages/drag-and-drop.md), [Grid Layout](../packages/grid-layout.md) and [Message Scroll](../packages/message-scroll.md).

<x-actions primary="Introduction" primary_href="../packages/introduction.md" secondary="See them together" secondary_href="../packages/example.md" />
