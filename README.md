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
| 0.8.x | 0.38 |
| 0.7.x | 0.38 |
| 0.6.x | 0.37 |
| 0.5.x | 0.37 |
| 0.4.x | 0.37 |
| 0.3.x | 0.34 |
| 0.2.x | 0.34 |

## 📦 Installation

### Stable Release (from crates.io)

Add the following dependency to your `Cargo.toml`:

```toml
[dependencies]
egui_component = "0.8.0"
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
egui_component = { version = "0.8.0", features = ["full"] }
```

### Optional Calendar Components

The `calendar` and `date_picker` components depend on the [`time`](https://crates.io/crates/time) crate and are therefore gated behind the `calendar` feature:

```toml
egui_component = { version = "0.8.0", features = ["calendar"] }
```

When this feature is disabled, neither component nor the `time` dependency is compiled.

### Optional Code Component

The `code` component with syntax highlighting depends on `egui_extras` with its [`syntect`](https://crates.io/crates/syntect) feature enabled. Because this adds a relatively large dependency, the component is gated behind the `code` feature:

```toml
egui_component = { version = "0.8.0", features = ["code"] }
```

### Image Loaders

`egui_component` enables only the SVG loader from `egui_extras` for its built-in icons. Call `egui_extras::install_image_loaders(ctx)` once during initialization.

To load other images, such as avatars from `http(s)://` or `file://` URLs using the `avatar` component, enable the corresponding loaders in **your own** `egui_extras` dependency:

```toml
egui_extras = { version = "0.38", features = ["http", "file", "image"] }
# Or enable all loaders:
# egui_extras = { version = "0.38", features = ["all_loaders"] }
```

### Optional Lucide Icons

Enable the `lucide_icon` feature to access the complete Lucide SVG icon set:

```toml
egui_component = { version = "0.8.0", features = ["lucide_icon"] }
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
use egui_component::components::button::{Button, ButtonStyle};
use egui_component::theme::{ButtonSize, ButtonVariant, UiTheme};

// 1. Set your theme once, when the app starts. Components read it from egui's
// context, in the light or dark mode egui's visuals are in.
//
// This example assumes you have a valid theme.json file.
// If you don't have one yet, you can create one using our Theme Generator:
// https://march-mitsuki.github.io/egui_component/theme-generator
fn setup(ctx: &egui::Context) {
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();
    egui_component::set_theme(ctx, ui_theme);
}

// 2. Add components as you would add egui's own widgets.
fn my_page(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if ui.add(Button::new("Solid")).clicked() {
            println!("Solid button clicked!");
        }

        for (text, variant) in [
            ("Surface", ButtonVariant::Surface),
            ("Outline", ButtonVariant::Outline),
            ("Ghost", ButtonVariant::Ghost),
        ] {
            let style = ButtonStyle::builder().variant(variant).build(ui);
            ui.add(Button::new(text).style(style));
        }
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

Fonts belong to an egui `Context`, as the theme does, and egui's own font table is the only catalog. Applications can use egui's default fonts, add embedded or downloaded font bytes with `font::add`, or put fonts in with egui's own `ctx.set_fonts` / `ctx.add_font`; `font::set_default` then picks the fonts components draw with, by name, from either. Changes take effect at the start of the next pass; there is nothing to call every frame.

```rust,ignore
use egui_component::font::{self, FontFace, FontWeight};

// Once your application has downloaded or read the font data:
font::set_family(ctx, "Inter", [FontFace::new(regular_bytes), FontFace::new(bold_bytes)])?;

// Read a collection file once; its faces share the bytes. Native only.
let cjk = FontFace::from_path("/path/to/NotoSansCJK-VF.otf.ttc")?;
font::add(ctx, "Noto Sans SC", cjk.index(2).y_offset(-0.07))?; // Face 2: Simplified Chinese
font::set_default(ctx, ["Inter", "Noto Sans SC"]); // Fallback order for missing glyphs
ctx.request_repaint(); // Wake up an idle application after asynchronous loading.

// Optional: egui's own widgets too, in the regular weight.
font::set_egui_family(ctx, egui::FontFamily::Proportional, ["Inter", "Noto Sans SC"]);

// During the UI pass, for text you lay out yourself:
let family = font::egui_family(ui.ctx(), Some("Inter"), FontWeight::Bold, false);
```

`font::add` puts one face into a family, `font::set_family` replaces a whole family, and `font::remove` takes one out. Adding the same face again changes nothing. Without `font::set_default`, components use every family added with `font::add`, in the order added. A name in `set_default` can also be the key of a font your application put in egui's table itself, such as egui's own `"Hack"`.

Font bytes are shared without copying: `FontFace::new` takes a `Vec<u8>`, `include_bytes!(..)` or a shared `Blob`. To use several faces of a font collection (`.ttc`/`.otc`), clone the same face and set its `index`. Variable fonts with a `wght` axis draw every weight on the axis, so one file can be a whole family from Thin to Black.

egui's `Proportional` and `Monospace` families stay as they are unless `font::set_egui_family` changes them. Code in Markdown and the `code` component draw with egui's `Monospace` followed by the default fonts, so they show Chinese, Japanese, and Korean (CJK) characters either way.

If your application later replaces egui's table with `ctx.set_fonts`, its table wins: faces added with `font::add` that it leaves out are gone, as are changes from `set_egui_family`, while the default fonts still apply to components, picked from the new table. Call `ctx.set_fonts` when your fonts change, not every frame.

In CJK font collections such as Noto Sans CJK, individual faces cover the same characters but render them using region-specific glyph variants. The face indices for Noto Sans CJK are:

| Index | Language / Region |
| --- | --- |
| 0 | Japanese |
| 1 | Korean |
| 2 | Simplified Chinese |
| 3 | Traditional Chinese |
| 4 | Hong Kong |

Add the face that matches your UI language. Add faces for other languages under separate names and select them through the text style's `font.family` field when needed.

egui vertically centers the entire line box, from ascender to descender. CJK fonts often have considerably more whitespace above Latin letters than below them, which can make the letters appear too low when placed alongside icons or other fonts. `FontFace::y_offset(factor)` shifts a face's glyphs downward by `factor` times the font size, or upward when negative, without affecting line height or layout. For Noto Sans CJK, a value of approximately `-0.07` helps visually center uppercase Latin letters.

Loading fonts from files or the system (`FontFace::from_path`, `FontFace::system`) is supported only on native platforms. Web applications should provide font bytes directly.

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
