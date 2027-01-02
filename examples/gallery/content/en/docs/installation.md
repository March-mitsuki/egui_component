---
title: Installation
description: Add egui_component to a Rust project, pick the optional features you need, and turn on the image loaders.
---

## Add the crate

Run this in your project, or add the line to `Cargo.toml` yourself:

```sh
cargo add egui_component
```

```toml
[dependencies]
egui_component = "0.8.0"
```

To follow the latest changes, depend on the main branch instead:

```toml
[dependencies]
egui_component = { git = "https://github.com/March-mitsuki/egui_component", branch = "main" }
```

## egui versions

Each release builds on one version of egui. Use the same egui in your app.

| egui_component | egui |
| --- | --- |
| 0.8.x | 0.38 |
| 0.7.x | 0.38 |
| 0.6.x | 0.37 |
| 0.5.x | 0.37 |
| 0.4.x | 0.37 |
| 0.3.x | 0.34 |
| 0.2.x | 0.34 |

## Optional features

The core components need no features. Turn on the ones you use:

```toml
egui_component = { version = "0.8.0", features = ["calendar", "lucide_icon"] }
```

| Feature | Adds | Extra dependency |
| --- | --- | --- |
| `calendar` | `calendar` and `date_picker` | `time` |
| `code` | Syntax-highlighted `code` | `syntect`, through `egui_extras` |
| `lucide_icon` | Every Lucide icon, bundled in the crate | None |
| `markdown` | Markdown documents and component mapping | `pulldown-cmark` |
| `ecml` | The ECML markup runtime, which is experimental | None |
| `full` | All of the above | All of the above |

Without a feature, neither its components nor its dependency are compiled.

## Image loaders

Icons are SVG images, so egui needs its image loaders. Call this once when the app starts:

```rust
egui_extras::install_image_loaders(&cc.egui_ctx);
```

egui_component only turns on the SVG loader of `egui_extras`. To load other images, such as an `avatar` from a URL or a file, turn on those loaders in your own `egui_extras` dependency:

```toml
egui_extras = { version = "0.38", features = ["http", "file", "image"] }
```

## The router

The router these pages use is a separate crate, `egui_component_router`, with no dependency on egui. See [Routing](routing.md).

```sh
cargo add egui_component_router
```
