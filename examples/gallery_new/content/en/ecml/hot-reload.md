---
title: Sources and hot reload
description: Where a template's text comes from, and how edits reach a running app.
---

## Usage

The source macro resolves paths relative to the calling crate's `Cargo.toml`. Native builds with debug assertions read the file and reload it about every 150 ms after you save; release and WASM builds embed the text at compile time. Templates are validated when loaded, and a replacement is applied at the next frame boundary while state and handlers are kept.

Changes to Rust code or registrations still require a rebuild.

## In Rust

```rust
rs
```
