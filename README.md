# egui_component

[English](README.md) | [中文](README.zh.md)

![egui_component_logo](images/logo.png)

[![Crates.io](https://img.shields.io/crates/v/egui_component.svg)](https://crates.io/crates/egui_component)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

[Live demo & docs](https://march-mitsuki.github.io/egui_component/)

![egui_component light screenshot](images/kv_light.png)

![egui_component dark screenshot](images/kv_dark.png)

## 🚀 Introduction

**egui_component** is a modern, non-intrusive component library built specifically for [egui](https://github.com/emilk/egui). It provides a set of preset component styles and a comprehensive styling system, offering out-of-the-box utility while giving developers full control over component appearance.

Thanks to its non-intrusive design, you can seamlessly use it in any `eframe` or custom `egui` framework without modifying your existing UI architecture.

## ✨ Features

- **🧩 Non-Intrusive**: Does not force a takeover of global `Visuals`; can coexist perfectly with native egui controls.
- **✨ Modern Styling**: Out-of-the-box modern component styles to enhance your application's visual quality.
- **🎨 Flexible Styling System**: Highly decoupled; every visual attribute of each component is fully customizable.
- **🌓 Color Mode Friendly**: Native support for dark/light mode switching.

## Supported egui versions

| `egui_component` | Supported egui version |
| --- | --- |
| 0.5.0 | 0.37 |
| 0.4.0 | 0.37 |
| 0.3.0 | 0.34 |
| 0.2.0 | 0.34 |

## 📦 Installation

### Stable Version (via crates.io)

Add the following dependency to your `Cargo.toml` file:

```
[dependencies]
egui_component = "0.5.0"
```

### Development Version (from the main branch)

Add the following dependency to your `Cargo.toml` file:

```
[dependencies]
egui_component = { git = "https://github.com/March-mitsuki/egui_component", branch = "main" }
```

### Optional features

| Feature | Provides |
| --- | --- |
| `calendar` | `calendar` and `date_picker` components (adds `time`) |
| `code` | Syntax-highlighted `code` component (adds `syntect`) |
| `lucide_icon` | The complete Lucide SVG icon set |
| `ecml` | Experimental ECML markup runtime |
| `markdown` | Markdown documents drawn with the theme, with element mapping (adds `pulldown-cmark`); see [MARKDOWN_DESIGN.md](MARKDOWN_DESIGN.md) |
| `full` | All of the above |

```toml
egui_component = { version = "0.5.0", features = ["full"] }
```

### Optional calendar components

`calendar` and `date_picker` depend on the [`time`](https://crates.io/crates/time) date library, so they live behind the `calendar` feature:

```toml
egui_component = { version = "0.5.0", features = ["calendar"] }
```

Without the feature, neither the components nor the `time` dependency are compiled.

### Optional code component

The syntax-highlighted `code` component uses `egui_extras` with [`syntect`](https://crates.io/crates/syntect), which is heavy, so it lives behind the `code` feature:

```toml
egui_component = { version = "0.5.0", features = ["code"] }
```

### Image loaders

`egui_component` only enables the SVG loader of `egui_extras`, which the built-in icons need. Call `egui_extras::install_image_loaders(ctx)` once at startup. To load other images, such as `avatar` URLs over `http(s)://` or `file://`, enable the matching loaders on your own `egui_extras` dependency:

```toml
egui_extras = { version = "0.37", features = ["http", "file", "image"] }
# or every loader:
# egui_extras = { version = "0.37", features = ["all_loaders"] }
```

### Optional Lucide icons

Enable `lucide_icon` for the complete vendored Lucide SVG set:

```toml
egui_component = { version = "0.5.0", features = ["lucide_icon"] }
```

```rust
use egui_component::icon::lucide;

let heart = lucide::HEART;
let arrow = lucide::get("arrow-down").unwrap();
// lucide::NAMES lists all available upstream names.
```

Pass these image sources to the icon/button components as usual. SVG strokes are
white so egui tinting controls their color; transparent fills stay transparent.
Without this feature, only the existing `icon::ICONS` set is compiled in.
Call `egui_extras::install_image_loaders(ctx)` once to enable SVG rendering.
Assets are bundled in the crate; builds and applications do not download icons.

## 📝 Quick Start

`egui_component` follows egui's Immediate Mode design philosophy. If you are familiar with egui, getting started will feel very natural.

```rust
use egui_component::components::button;
use egui_component::theme::{UiTheme, ColorMode};

fn my_page(ui: &mut egui::Ui) {
    // 1. Load theme configuration (Recommended to load once during app initialization and store in global or persistent state)
    // 
    // Example code assumes you have a valid theme.json
    // If you don't have one yet, you can generate it using our online tool:
    // https://march-mitsuki.github.io/egui_component/en/theme-generator
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();

    // 2. Select the current color mode (e.g., using the dark theme)
    let theme = &ui_theme.dark;

    ui.horizontal(|ui| {
        // Use built-in presets for quick rendering and interaction handling
        if button::render(ui, "Solid", button::Style::new_solid_md(theme), Default::default()).clicked() {
            println!("Solid button clicked!");
        }

        button::render(ui, "Surface", button::Style::new_surface_md(theme), Default::default());
        button::render(ui, "Outline", button::Style::new_outline_md(theme), Default::default());
        button::render(ui, "Ghost", button::Style::new_ghost_md(theme), Default::default());
    });
}
```

## 📖 Examples

See `examples/` for more examples. Explore components in the [online gallery](https://march-mitsuki.github.io/egui_component/), or run the native gallery from the repository root:

```sh
cargo run -p egui-component-gallery
```

For local browser setup and builds, see the [contribution guide](CONTRIBUTING.md#development-setup).

### Using with Bevy

See the [examples/bevy](examples/bevy/) directory.

### Dynamic fonts

Use egui's default fonts, or load bundled or runtime font bytes through `FONT_MANAGER`. Call `FONT_MANAGER.apply(ctx)` during each egui UI pass before rendering components, and perform font family lookups within the UI pass.

```rust,ignore
use egui_component::consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER};
use egui_component::font::{manager::FontManager, weight::FontWeight};
use std::sync::Arc;

// After downloading or reading font bytes (application-owned I/O):
FONT_MANAGER.replace_family(DEFAULT_FONT_FAMILY_ALIAS, &[
    (Arc::new(regular_bytes), 0),
    (Arc::new(bold_bytes), 0),
])?;
// One collection file, read once: its faces share the bytes.
let cjk = FontManager::read_file("/path/to/NotoSansCJK-VF.otf.ttc")?; // native only
FONT_MANAGER.load_from_bytes("cjk", cjk.clone(), 2)?; // face 2: Simplified Chinese
FONT_MANAGER.set_fallback_chain(&["cjk"]);
FONT_MANAGER.set_y_offset_factor("cjk", -0.07); // Draw CJK glyphs a little higher.
ctx.request_repaint(); // Wake an idle application after asynchronous loading.

// During the UI pass, before rendering components:
FONT_MANAGER.apply(ctx);
let family = FONT_MANAGER.get_egui_font_family(ctx, DEFAULT_FONT_FAMILY_ALIAS, FontWeight::Bold, false);
```

Use `replace_family` to replace a whole family, `load_from_bytes` to add or replace a single font, and `set_fallback_chain` to configure missing-character fallback. Monospace text falls back too: after egui's monospace fonts come the default family and each family in the fallback chain, at Regular weight, so code blocks and `code` show CJK characters as well. Font bytes are shared, not copied: pass them in an `Arc`, and clone one to register several faces of a collection (`.ttc`/`.otc`) by index. A variable font with a `wght` axis draws every weight, so one file gives a family Regular through Bold. Remove fonts with `remove_face` or `remove_family`. After asynchronous loading, call `ctx.request_repaint()` to display the update.

The faces of a CJK collection such as Noto Sans CJK cover the same characters but draw them in different regions' shapes (Noto Sans CJK: 0 Japanese, 1 Korean, 2 Simplified Chinese, 3 Traditional Chinese, 4 Hong Kong). Register the face that matches the UI's language as the default family or first in the fallback chain, and others under their own names for text in another language, selected with the text style's `font_family`.

egui centers a line's whole box, ascent to descent, so a font with much more room above its letters than below, as CJK fonts often have, draws text low next to icons and other fonts. `set_y_offset_factor(family, factor)` moves a family's glyphs down by `factor` times the font size, or up when negative, wherever they are drawn, fallbacks included, without changing line heights or layout. About `-0.07` centers Noto Sans CJK's capitals; `0.0` removes the shift.

File and system font loading are native-only; Web applications should supply font bytes. Provide existing application fonts through `FontManager::with_base_fonts` or `set_base_fonts`, then let that manager handle subsequent Context font updates.

The gallery's [Fonts guide](https://march-mitsuki.github.io/egui_component/en/docs/fonts) covers font switching, fallback, and loading font bytes at runtime.

### Markdown (optional)

Enable the `markdown` feature to draw Markdown documents with the theme and components.

```sh
cargo run --features markdown --example md_hello_world
```

More examples: `md_component_mapping` draws chosen elements its own way, as MDX's `components` do (also needs the `code` feature); `md_live_editor` previews a document as it is typed; `md_outline` adds an outline and routes links between pages; `md_includes` shows code blocks read from files the compiler checks; `md_ecml` (also needs the `ecml` feature) loads a `.md` file with ECML in it through `Builder::load_markdown`; `ecml_md_mapping` (also needs `ecml`) draws Markdown in an ECML template with `<markdown>`, its headings, quotes and list items drawn by ECML components mapped with `Builder::markdown_element`. See [MARKDOWN_DESIGN.md](MARKDOWN_DESIGN.md) for the design.

### ECML (optional)

Enable the `ecml` feature for component-named markup and native Debug template hot reload that preserves Rust state.

```sh
cargo run --features ecml --example ecml_hello_world
```

Edit `examples/ecml_hello_world/counter.ecml` while the app runs. 

This is **experimental**; see the gallery's [ECML page](https://march-mitsuki.github.io/egui_component/en/ecml/introduction) for the syntax with live demos, and the [ECML example guide](examples/ecml_hello_world/README.md) for integration and hot reload.

## 🌍 Who's using egui_component ?

- [ChiyoCast](https://chiyocast.com): cloud-native streaming software custom-built for next-gen creators.

If you're using egui_component too, feel free to open an issue to get your project listed here!

## Contributing

Contributions are welcome; see [the contribution guide](CONTRIBUTING.md).

## 📄 LICENSE

This repository and all its included packages are released under the **MIT License**.
