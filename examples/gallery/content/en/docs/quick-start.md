---
title: Quick start
description: Build a first eframe window with a theme and a few components, step by step.
---

## 1. Get a theme

Components take their colors and sizes from a `Theme`. A theme lives in a `theme.json` file that holds a light and a dark mode. Make one with [the theme generator](../theme-generator), or start from the `theme.json` in the repository's `examples` folder, and put it next to your `main.rs`.

## 2. Set it once

Read the file when the app starts and give it to egui's context. Every component reads it from there, in the light or dark mode egui's visuals are in:

```rust
use egui_component::theme::UiTheme;

#[derive(Default)]
struct App {
    name: String,
    agreed: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // Icons are SVG images.
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();
        egui_component::set_theme(&cc.egui_ctx, ui_theme);
        Self::default()
    }
}
```

## 3. Draw components

Add components in your UI code as you would add egui's widgets. Each `ui.add` returns an egui `Response`, so you read clicks and changes as usual.

```rust
use egui_component::components::{
    button::Button,
    checkbox::Checkbox,
    text::{Text, TextStyle, TextVariant},
    text_edit::TextEdit,
};

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 12.0;
            let heading = TextStyle::builder().variant(TextVariant::Heading).build(ui);
            ui.add(Text::new("Create an account").style(heading));
            ui.add(TextEdit::singleline(&mut self.name).hint_text("Your name"));
            ui.add(Checkbox::new(&mut self.agreed, "I agree"));
            if ui.add(Button::new("Continue")).clicked() {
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
