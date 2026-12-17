---
title: アイコン
description: コンポーネントが使う組み込みアイコン、feature で使える Lucide アイコン全セット、そして自分の SVG。
---

<x-demo of="Component::Icon" />

## 画像ローダーを有効にする

アイコンは SVG 画像です。アプリの起動時に一度呼び出します：

```rust
egui_extras::install_image_loaders(&cc.egui_ctx);
```

## Lucide アイコン

`lucide_icon` feature を有効にすると、[Lucide](https://lucide.dev) のアイコンがすべて使えます。クレートに同梱されているので、ビルド時にも実行時にもダウンロードはありません。

```rust
use egui_component::icon::lucide;

let heart = lucide::HEART;
// Lucide の名前で取得します。名前の一覧は lucide::NAMES にあります。
let arrow = lucide::get("arrow-down").unwrap();
```

## アイコンの使いどころ

アイコンは `egui::ImageSource` なので、画像を受け取るどのコンポーネントにも、egui の `Image` にも渡せます：

```rust
icon::render(ui, lucide::INBOX, icon::Style::new(theme), Default::default());
button::render(ui, "Next", button::Style::new_solid_md(theme).icon_right(ButtonIcon::Some(lucide::ARROW_RIGHT)), Default::default());
icon_button::render(ui, lucide::SETTINGS, "Settings", icon_button::Style::new_ghost_md(theme));
```

## 自分の SVG

SVG は白で描き、空けたい部分は透明にします。コンポーネントは白をスタイルの色で着色するので、同じファイルがライトでもダークでも使えます：

```rust
let logo = egui::include_image!("../assets/logo.svg");
```

> [!TIP]
> ボタンはアイコンを正方形の中に描きます。横長のアイコンは正方形の `viewBox` にしないと、つぶれて表示されます。

## 組み込みアイコン

feature なしでも、`icon::ICONS` にはコンポーネント自身が使う `close`、`arrow_down`、`success`、`warning`、`error` などのアイコンがあります。
