---
title: クイックスタート
description: テーマといくつかのコンポーネントを使った最初の eframe ウィンドウを、順を追って作ります。
---

## 1. テーマを用意する

コンポーネントの色とサイズは `Theme` から取られます。テーマはライトとダークの両方を持つ `theme.json` ファイルに入っています。[テーマジェネレーター](../theme-generator)で作るか、リポジトリの `examples` フォルダーにある `theme.json` から始めて、`main.rs` の隣に置きます。

## 2. 一度だけ読み込む

アプリの起動時にファイルを読み、結果をアプリの状態に保持します：

```rust
use egui_component::theme::UiTheme;

struct App {
    theme: UiTheme,
    name: String,
    agreed: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // アイコンは SVG 画像です。
        egui_extras::install_image_loaders(&cc.egui_ctx);
        Self {
            theme: UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap(),
            name: String::new(),
            agreed: false,
        }
    }
}
```

## 3. コンポーネントを描く

カラーモードを選び、UI コードでコンポーネントを呼び出します。`render` はどれも egui の `Response` を返すので、クリックや変更はいつも通り読み取れます。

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

## 4. 実行する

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
> [コンポーネント](../components/accordion.md)の各ページに、すべての例のコードがあります。`ui` 関数にコピーすれば試せます。

## 次のステップ

- [テーマ](theming.md)：テーマの中身と、自分のテーマの作り方。
- [コンポーネントのスタイル](styling.md)：テーマを変えずに 1 つのコンポーネントだけ変えます。
- [カラーモード](color-mode.md)：ライトとダークを切り替えます。
