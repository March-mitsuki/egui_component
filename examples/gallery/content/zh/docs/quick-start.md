---
title: 快速开始
description: 一步步做出第一个带主题和几个组件的 eframe 窗口。
---

## 1. 准备主题

组件的颜色和尺寸都来自 `Theme`。主题保存在一个 `theme.json` 文件里，同时包含亮色和暗色两种模式。可以用[主题生成器](../theme-generator)生成一个，也可以从仓库 `examples` 文件夹里的 `theme.json` 开始，把它放在 `main.rs` 旁边。

## 2. 设置一次

在应用启动时读取文件，交给 egui 的 context。每个组件都从那里读取主题，并按 egui 的 visuals 当前的亮色或暗色模式绘制：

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

## 3. 绘制组件

像添加 egui 控件一样，在 UI 代码里添加组件。每个 `ui.add` 都返回 egui 的 `Response`，所以照常读取点击和修改。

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

## 4. 运行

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
> [组件](../components/accordion.md)下的每一页都有每个示例的代码。复制一段到你的 `ui` 函数里就能试。

## 接下来

- [主题](theming.md)：主题里有什么，怎么做自己的主题。
- [组件样式](styling.md)：不改主题，只改某一个组件。
- [颜色模式](color-mode.md)：在亮色和暗色之间切换。
