---
title: Quick start
description: Build a first eframe window with a theme and a few components, step by step.
---

## 1. Get a theme

Components take their colors and sizes from a `Theme`. A theme lives in a `theme.json` file that holds a light and a dark mode. Make one with [the theme generator](../theme-generator), or start from the `theme.json` in the repository's `examples` folder, and put it next to your `main.rs`.

## 2. Load it once

Read the file when the app starts and keep the result in your app's state:

```rust
use egui_component::theme::UiTheme;

struct App {
    theme: UiTheme,
    name: String,
    agreed: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Icons are SVG images.
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Self {
            theme: UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap(),
            name: String::new(),
            agreed: false,
        }
    }
}
```

## 3. Draw components

Pick a color mode, then call components in your UI code. Each `render` returns an egui `Response`, so you read clicks and changes as usual.

```rust
use egui_component::components::{button, checkbox, text, text_edit};

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let theme = &self.theme.light;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            text::render(ui, "Create an account", text::Style::new_heading(theme), Default::default());
            text_edit::render(
                ui,
                &mut self.name,
                text_edit::Style::new_outline_md(theme),
                text_edit::Options::default().placeholder("Your name"),
            );
            checkbox::render(ui, &mut self.agreed, checkbox::Style::new(theme), checkbox::Options::default().label("I agree"));
            if button::render(ui, "Continue", button::Style::new_solid_md(theme), Default::default()).clicked() {
                println!("Hello, {}", self.name);
            }
        });
    }
}
```

## 4. Run it

```rust
fn main() -> eframe::Result {
    eframe::run_native(
        "My app",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
```

> [!TIP]
> Every component page under [Components](../components/accordion.md) shows the code of each example. Copy one into your `ui` function to try it.

## Next steps

- [Theming](theming.md) explains what a theme holds and how to make your own.
- [Styling components](styling.md) changes one component without changing the theme.
- [Color mode](color-mode.md) switches between light and dark.
