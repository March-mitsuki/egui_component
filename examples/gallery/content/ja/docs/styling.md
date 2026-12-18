---
title: コンポーネントのスタイル
description: プリセットから始めて、高さから配色まで、コンポーネントのスタイルのどのフィールドも変えられます。
---

## プリセット

どのコンポーネントにも `Style` と、テーマから作られるプリセットがあります。ボタンには `new_solid_md` や `new_ghost_sm` のようにバリアントとサイズごとのプリセットがあり、さらに `new_solid_md_color(theme, theme.colors.red)` のようにカラースケールを受け取るものもあります。

<x-demo of="Component::Button" example="sizes" />

## 1 つのフィールドだけ変える

スタイルはビルダーメソッドを持つただの構造体です。いちばん近いプリセットから始めて、違うフィールドだけ変えます：

<x-demo of="Component::Button" example="custom" />

フィールドは公開されているので、直接代入もできます：

```rust
let mut style = button::Style::new_outline_md(theme);
style.height = 40.0;
style.font_weight = FontWeight::SemiBold;
```

## 自分のプリセットにする

同じスタイルをあちこちで使うなら、アプリの中で名前を付けます。ただの関数です：

```rust
fn toolbar_button(theme: &Theme) -> button::Style {
    button::Style::new_ghost_sm(theme)
        .font_weight(FontWeight::Regular)
        .content_align(egui::Align::Min)
}
```

## スタイルとオプション

見た目は `Style` に、振る舞いは `Options` にあります。無効や読み込み中の状態、スクリーンリーダーでの名前、リンクの開き方などです。オプションには既定値があるので、たいていは `Default::default()` を渡します。

```rust
let options = button::Options::default().state(button::ButtonState::Loading);
button::render(ui, "Saving", button::Style::new_solid_md(theme), options);
```

> [!TIP]
> すべてのコンポーネントの見た目を変えたいときは[テーマ](theming.md)を変えます。スタイルは 1 つのコンポーネント、またはアプリの中の 1 種類のコンポーネントのためのものです。
