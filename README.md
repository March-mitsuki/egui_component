# egui_component

[![Crates.io](https://img.shields.io/crates/v/egui_component.svg)](https://crates.io/crates/egui_component)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

<br/>
<div align="center">
<a href="https://march-mitsuki.github.io/egui_component/"><img src="https://raw.githubusercontent.com/March-mitsuki/egui_component/refs/heads/main/images/logo.png" width="400"></a>

<br/>

👉 [Live Demos & Documentation](https://march-mitsuki.github.io/egui_component/) 👈

<br/>

[English](README.md) | [中文](README.zh.md)
</div>

egui_component is a modern, non-intrusive component library built for [egui](https://github.com/emilk/egui).

egui_component is framework-agnostic and works with any framework that supports egui, including `eframe` and `bevy`.

![egui_component light screenshot](images/kv_light.png)

![egui_component dark screenshot](images/kv_dark.png)

## 🚀 Features

- **🧩 Non-Intrusive**: Leaves the global `Visuals` untouched, allowing seamless integration with native egui widgets and other egui component libraries.
- **✨ Modern Design**: Beautifully designed components that give your application a polished look out of the box.
- **🎨 Flexible Styling System**: A highly decoupled styling system gives you full control over the appearance of every component. An official [Theme Generator](https://march-mitsuki.github.io/egui_component/theme-generator) helps you quickly build a custom color palette for your brand.
- **🌓 Light & Dark Mode**: Built-in support for switching between light and dark modes.

## Supported egui Versions

| `egui_component` | Supported egui Version |
| --- | --- |
| 0.5.x | 0.37 |
| 0.4.x | 0.37 |
| 0.3.x | 0.34 |
| 0.2.x | 0.34 |

## 📦 Installation

### Stable Release (from crates.io)

Add the following dependency to your `Cargo.toml`:

```toml
[dependencies]
egui_component = "0.5.1"
```

### Development Version (from the main branch)

Add the following dependency to your `Cargo.toml`:

```toml
egui_component = { git = "https://github.com/March-mitsuki/egui_component", branch = "main" }
```

### Optional Features

| Feature | Description |
| --- | --- |
| `calendar` | `calendar` and `date_picker` components (adds `time`) |
| `code` | `code` component with syntax highlighting (adds `syntect`) |
| `lucide_icon` | Complete Lucide SVG icon set |
| `ecml` | Experimental ECML markup language runtime |
| `markdown` | Themed Markdown rendering with customizable element mappings (adds `pulldown-cmark`). See [MARKDOWN_DESIGN.md](MARKDOWN_DESIGN.md) |
| `full` | All of the above |

```toml
egui_component = { version = "0.5.1", features = ["full"] }
```

### Optional Calendar Components

The `calendar` and `date_picker` components depend on the [`time`](https://crates.io/crates/time) crate and are therefore gated behind the `calendar` feature:

```toml
egui_component = { version = "0.5.1", features = ["calendar"] }
```

When this feature is disabled, neither component nor the `time` dependency is compiled.

### Optional Code Component

The `code` component with syntax highlighting depends on `egui_extras` with its [`syntect`](https://crates.io/crates/syntect) feature enabled. Because this adds a relatively large dependency, the component is gated behind the `code` feature:

```toml
egui_component = { version = "0.5.1", features = ["code"] }
```

### Image Loaders

`egui_component` enables only the SVG loader from `egui_extras` for its built-in icons. Call `egui_extras::install_image_loaders(ctx)` once during initialization.

To load other images, such as avatars from `http(s)://` or `file://` URLs using the `avatar` component, enable the corresponding loaders in **your own** `egui_extras` dependency:

```toml
egui_extras = { version = "0.37", features = ["http", "file", "image"] }
# Or enable all loaders:
# egui_extras = { version = "0.37", features = ["all_loaders"] }
```

### Optional Lucide Icons

Enable the `lucide_icon` feature to access the complete Lucide SVG icon set:

```toml
egui_component = { version = "0.5.1", features = ["lucide_icon"] }
```

```rust
use egui_component::icon::lucide;

let heart = lucide::HEART;
let arrow = lucide::get("arrow-down").unwrap();
// lucide::NAMES contains all upstream icon names.
```

These image sources can be passed directly to the existing icon and button components. SVG strokes are white to support egui's tinting functionality, while transparent fills remain unchanged.

When this feature is disabled, only the existing `icon::ICONS` set is compiled.

Call `egui_extras::install_image_loaders(ctx)` once during initialization to enable SVG rendering.

All icons are bundled with the crate. No downloads are required at build time or runtime.

## 📝 Quick Start

`egui_component` follows egui's immediate mode design philosophy. If you're already familiar with egui, you'll feel right at home.

```rust
use egui_component::components::button;
use egui_component::theme::{UiTheme, ColorMode};

fn my_page(ui: &mut egui::Ui) {
    // 1. Load your theme configuration.
    // We recommend loading it once during application initialization
    // and storing it in global or persistent application state.
    //
    // This example assumes you have a valid theme.json file.
    // If you don't have one yet, you can create one using our Theme Generator:
    // https://march-mitsuki.github.io/egui_component/theme-generator
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();

    // 2. Select the current color mode (dark mode in this example).
    let theme = &ui_theme.dark;

    ui.horizontal(|ui| {
        // Render components and handle interactions using built-in style presets.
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

Explore the [examples/](examples/) directory for more examples. You can try the components in the [online Gallery](https://march-mitsuki.github.io/egui_component/) or run the desktop version from the repository root:

```sh
cargo run -p egui-component-gallery
```

For instructions on running and building the browser version locally, see the [Contributing Guide](CONTRIBUTING.md#development-environment).

### Using egui_component with Bevy

See the [examples/bevy](examples/bevy/) directory.

### Dynamic Fonts

Applications can use egui's default fonts or load embedded fonts and dynamically acquired font bytes through `FONT_MANAGER`.

Call `FONT_MANAGER.apply(ctx)` during each egui UI pass, before rendering any components. Font lookup methods should also be called within a UI pass.

```rust,ignore
use egui_component::consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER};
use egui_component::font::{manager::FontManager, weight::FontWeight};
use std::sync::Arc;

// Once your application has downloaded or read the font data,
// pass the bytes to the font manager:
FONT_MANAGER.replace_family(DEFAULT_FONT_FAMILY_ALIAS, &[
    (Arc::new(regular_bytes), 0),
    (Arc::new(bold_bytes), 0),
])?;

// Read the collection file only once. All faces share the same bytes.
let cjk = FontManager::read_file("/path/to/NotoSansCJK-VF.otf.ttc")?; // Native only
FONT_MANAGER.load_from_bytes("cjk", cjk.clone(), 2)?; // Face 2: Simplified Chinese
FONT_MANAGER.set_fallback_chain(&["cjk"]);
FONT_MANAGER.set_y_offset_factor("cjk", -0.07); // Shift CJK glyphs slightly upward.
ctx.request_repaint(); // Wake up an idle application after asynchronous loading.

// During the UI pass, before rendering components:
FONT_MANAGER.apply(ctx);
let family = FONT_MANAGER.get_egui_font_family(ctx, DEFAULT_FONT_FAMILY_ALIAS, FontWeight::Bold, false);
```

Use `replace_family` to replace an entire font family, `load_from_bytes` to add or replace an individual font face, and `set_fallback_chain` to configure fallback fonts for missing glyphs.

Monospace text also supports font fallback. After egui's monospace fonts, the font manager falls back to the default font family, followed by the Regular weight of each family in the fallback chain. This allows code blocks and the `code` component to display Chinese, Japanese, and Korean (CJK) characters.

Font bytes are shared without copying. Wrap them in an `Arc` before passing them to the font manager. To register multiple faces from a font collection (`.ttc`/`.otc`) by index, simply clone the same `Arc`.

Variable fonts with a `wght` axis can render multiple font weights, allowing a single file to provide an entire family's weights from Regular to Bold.

Use `remove_face` or `remove_family` to remove fonts. After asynchronous loading completes, call `ctx.request_repaint()` to display the updated fonts.

In CJK font collections such as Noto Sans CJK, individual faces cover the same characters but render them using region-specific glyph variants. The face indices for Noto Sans CJK are:

| Index | Language / Region |
| --- | --- |
| 0 | Japanese |
| 1 | Korean |
| 2 | Simplified Chinese |
| 3 | Traditional Chinese |
| 4 | Hong Kong |

Register the face that matches your UI language as the default font family or place it first in the fallback chain. Register faces for other languages under separate names and select them through the text style's `font_family` property when needed.

egui vertically centers the entire line box, from ascender to descender. CJK fonts often have considerably more whitespace above Latin letters than below them, which can make the letters appear too low when placed alongside icons or other fonts.

`set_y_offset_factor(family, factor)` shifts the glyphs of a font family downward by `factor` times the font size. Negative values shift them upward. The offset applies wherever the font family is rendered, including when it is used as a fallback, without affecting line height or layout.

For Noto Sans CJK, a value of approximately `-0.07` helps visually center uppercase Latin letters. Set it to `0.0` to reset the offset.

Loading fonts from files or the system is supported only on native platforms. Web applications should provide font bytes directly.

If your application already has its own fonts, you can supply them through `FontManager::with_base_fonts` or `set_base_fonts` and let the font manager handle subsequent updates to the egui `Context` fonts.

The Gallery's [Font Guide](https://march-mitsuki.github.io/egui_component/docs/fonts) covers font switching, missing glyph fallback, and loading font data at runtime.

### Markdown (Optional)

Enable the `markdown` feature to render Markdown documents using your theme and components.

```sh
cargo run --features markdown --example md_hello_world
```

Additional examples:

- `md_component_mapping` — Customize how individual Markdown elements are rendered, similar to the `components` API in MDX. Also requires the `code` feature.
- `md_live_editor` — Edit Markdown with a live preview.
- `md_outline` — Add a table of contents and let your application handle links between pages.
- `md_includes` — Display compiler-checked source files in code blocks.
- `md_ecml` — Load `.md` files containing ECML using `Builder::load_markdown`. Also requires the `ecml` feature.
- `ecml_md_mapping` — Render Markdown inside ECML templates using `<markdown>`, with headings, blockquotes, and list items rendered by ECML components mapped through `Builder::markdown_element`. Also requires the `ecml` feature.

See [MARKDOWN_DESIGN.md](MARKDOWN_DESIGN.md) for design details.

### ECML (Optional)

Enable the `ecml` feature to declare user interfaces using tags that match the names of component modules. Native debug builds also support hot reloading templates while preserving Rust state.

```sh
cargo run --features ecml --example ecml_hello_world
```

Once the example is running, try editing `examples/ecml_hello_world/counter.ecml`.

ECML is an **experimental** prototype. Visit the Gallery's [ECML page](https://march-mitsuki.github.io/egui_component/ecml/introduction) for syntax documentation and interactive demos. For integration and hot reloading instructions, see the [ECML example guide](examples/ecml_hello_world/README.md).

## 🌍 Who's Using egui_component?

- [ChiyoCast](https://chiyocast.com): Cloud-native live streaming software built for the next generation of streamers.

Using egui_component in your own project? Open an issue and we'd be happy to feature it here!

## Contributing

Contributions are welcome! See the [Contributing Guide](CONTRIBUTING.md) for details.

## 📄 License

This repository and all packages it contains are released under the **MIT License**.
