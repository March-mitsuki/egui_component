---
title: コンポーネントのスタイル
description: コンポーネントのスタイルをテーマから作り、高さから配色まで、どのフィールドも変えられます。
---

## テーマから作る

どのコンポーネントにも `ButtonStyle` のようなスタイルの構造体があり、その builder でテーマから作ります。スタイルを設定しなければコンポーネントは既定の見た目になります。たとえばボタンはソリッドの中サイズです。`ButtonStyle::builder()` は `.variant(..)`、`.size(..)`、`.color(..)` など見た目を決める選択肢を取り、どれにも既定値があります。`.build(ui)` がテーマとカラーモードを `ui` から読みます：

```rust
use egui_component::components::button::{Button, ButtonStyle};
use egui_component::theme::{ButtonSize, ButtonVariant};

let ghost = ButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui);
ui.add(Button::new("Cancel").style(ghost));
```

<x-demo of="Component::Button" example="sizes" />

## 1 つのフィールドだけ変える

スタイルは公開フィールドを持つただのデータです。目的に一番近いスタイルから始めて、違うフィールドだけを変えます：

<x-demo of="Component::Button" example="custom" />

ボタンの色は `palette` に、サイズは `metrics` に、文字のフォントは `font` に入っているので、どれかを丸ごと差し替えることもできます：

```rust
let mut style = ButtonStyle::builder().variant(ButtonVariant::Outline).build(ui);
style.metrics.min_height = 40.0;
style.font.weight = FontWeight::SemiBold;
```

## 自分のスタイルにする

同じスタイルをあちこちで使うなら、アプリの中で名前を付けます。ふつうの関数です：

```rust
fn toolbar_button(ui: &egui::Ui) -> ButtonStyle {
    let mut style = ButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui);
    style.font.weight = FontWeight::Regular;
    style
}
```

## スタイルと振る舞い

スタイルが決めるのは見た目だけです。コンポーネントが何をするかはビルダーで設定します：文字とアイコン、読み込み中かどうか、スクリーンリーダーでの名前。無効なコンポーネントは egui の `ui.add_enabled` で追加するので、1 つのスタイルをどの状態でも使えます：

```rust
ui.add_enabled(false, Button::new("Save").style(style));
ui.add(Button::new("Saving").style(style).loading(true));
```

> [!TIP]
> すべてのコンポーネントの見た目を変えたいときは[テーマ](theming.md)を変えます。スタイルは 1 つのコンポーネント、またはアプリの中の 1 種類のコンポーネントのためのものです。
