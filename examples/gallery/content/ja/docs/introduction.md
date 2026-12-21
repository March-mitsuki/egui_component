---
title: はじめに
description: egui のためのモダンな UI コンポーネント。テーマと柔軟なスタイルシステムを備え、既存のウィジェットと並べて使えます。
---

<x-demo of="Component::Button" />

## これは何か

egui_component は [egui](https://github.com/emilk/egui) のための UI コンポーネント集です。ボタン、入力欄、メニュー、ダイアログ、カレンダーなどがあります。どのコンポーネントも egui のウィジェットで、egui 標準のものと同じように UI コードに追加し、そのままでモダンな見た目で描画されます。

## 設計方針

- **既存の UI に干渉しない。** egui 全体の `Visuals` を書き換えません。egui 標準のウィジェットと並べて、どの `eframe` アプリや独自の egui 統合でも使えます。
- **そのままで整った見た目。** どのコンポーネントも見た目をテーマから取るので、設定なしで完成した画面になります。
- **すべて調整できる。** スタイルはただの構造体です。`ButtonStyle::builder().build(ui)` から始めて、高さ、余白、色、角丸、太さなど、どのフィールドも変えられます。
- **ライトとダーク。** 1 つのテーマに両方のカラーモードが入っていて、コンポーネントは egui の visuals が今いる方で描画されます。

## コンポーネントの呼び出し方

コンポーネントは egui 標準のウィジェットと同じくビルダーです。`new` で作り、違うところをメソッドで設定し、`ui.add` で追加すると egui の `Response` が返ります。カードやダイアログのように他の内容を包むコンポーネントは、代わりに最後に `show` とクロージャーを書きます。

```rust
use egui_component::components::button::Button;

if ui.add(Button::new("Save")).clicked() {
    save();
}
```

色とサイズは、アプリが `egui_component::set_theme` で一度だけ設定するテーマから取られます。テーマの中身は[テーマ](theming.md)で、1 つのコンポーネントの見た目だけを変える方法は[コンポーネントのスタイル](styling.md)で説明します。

## 含まれるもの

コアのコンポーネントに追加の依存はありません。一部はオプションの Cargo feature で、使うものだけをビルドします：

| Feature | 追加されるもの |
| --- | --- |
| `calendar` | `calendar` と `date_picker` |
| `code` | シンタックスハイライト付きの `code` |
| `lucide_icon` | Lucide アイコン全セット |
| `markdown` | テーマに沿って描画される Markdown 文書 |
| `ecml` | ホットリロード対応の egui 用マークアップ言語 [ECML](../ecml/quick-start.md) |
| `full` | 上記すべて |

## 次に読むもの

- [インストール](installation.md)：クレートを追加し、feature を選びます。
- [クイックスタート](quick-start.md)：最初のウィンドウを順に作ります。
- [コンポーネント](../components/accordion.md)：すべてのコンポーネントのライブ例とコード。
