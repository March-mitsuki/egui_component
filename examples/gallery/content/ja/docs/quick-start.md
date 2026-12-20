---
title: クイックスタート
description: テーマといくつかのコンポーネントを使った最初の eframe ウィンドウを、順を追って作ります。
---

## 1. テーマを用意する

コンポーネントの色とサイズは `Theme` から取られます。テーマはライトとダークの両方を持つ `theme.json` ファイルに入っています。[テーマジェネレーター](../theme-generator)で作るか、リポジトリの `examples` フォルダーにある `theme.json` から始めて、`main.rs` の隣に置きます。

## 2. 一度だけ設定する

アプリの起動時にファイルを読み、egui のコンテキストに渡します。どのコンポーネントもそこからテーマを読み、egui の visuals が今いるライトかダークのモードで描画されます：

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

## 3. コンポーネントを描く

egui のウィジェットと同じように、UI コードにコンポーネントを追加します。`ui.add` はそれぞれ egui の `Response` を返すので、クリックや変更はいつも通り読めます。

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
