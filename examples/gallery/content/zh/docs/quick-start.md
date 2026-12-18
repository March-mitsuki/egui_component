---
title: 快速开始
description: 一步步做出第一个带主题和几个组件的 eframe 窗口。
---

## 1. 准备主题

组件的颜色和尺寸都来自 `Theme`。主题保存在一个 `theme.json` 文件里，同时包含亮色和暗色两种模式。可以用[主题生成器](../theme-generator)生成一个，也可以从仓库 `examples` 文件夹里的 `theme.json` 开始，把它放在 `main.rs` 旁边。

## 2. 加载一次

在应用启动时读取文件，把结果保存在应用的状态里：

```rust
use egui_component::theme::UiTheme;

struct App {
    theme: UiTheme,
    name: String,
    agreed: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // 图标是 SVG 图片。
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Self {
            theme: UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap(),
            name: String::new(),
            agreed: false,
        }
    }
}
```

## 3. 绘制组件

选一种颜色模式，然后在 UI 代码里调用组件。每个 `render` 都返回 egui 的 `Response`，点击和修改照常读取。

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
