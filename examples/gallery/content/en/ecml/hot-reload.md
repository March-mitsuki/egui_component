---
title: Sources and hot reload
description: Where a template's text comes from, and how edits reach a running app.
---

## Usage

The source macro resolves paths relative to the calling crate's `Cargo.toml`. Native builds with debug assertions read the file and reload it about every 150 ms after you save; release and WASM builds embed the text at compile time. Templates are validated when loaded, and a replacement is applied at the next frame boundary while state and handlers are kept.

Changes to Rust code or registrations still require a rebuild.

## In Rust

```rust
// Debug native: file + hot reload. Release and WASM: embedded.
let source = ecml::source!("ui/form.ecml");
// Explicit overrides:
let source = ecml::Source::inline("form.ecml", text);
let source = ecml::Source::file("ui/form.ecml"); // native only
// Queue a replacement for the next frame:
view.replace(new_text);
```
