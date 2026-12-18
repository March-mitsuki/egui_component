---
title: はじめに
description: egui のためのモダンな UI コンポーネント。テーマと柔軟なスタイルシステムを備え、既存のウィジェットと並べて使えます。
---

<x-demo of="Component::Button" />

## これは何か

egui_component は [egui](https://github.com/emilk/egui) のための UI コンポーネント集です。ボタン、入力欄、メニュー、ダイアログ、カレンダーなどがあります。どのコンポーネントも普通の関数で、egui のウィジェットと同じように UI コードから呼び出し、そのままでモダンな見た目で描画されます。

## 設計方針

- **既存の UI に干渉しない。** egui 全体の `Visuals` を書き換えません。egui 標準のウィジェットと並べて、どの `eframe` アプリや独自の egui 統合でも使えます。
- **そのままで整った見た目。** どのコンポーネントにも `button::Style::new_solid_md(theme)` のようなプリセットがあり、設定なしで完成した画面になります。
- **すべて調整できる。** スタイルはただの構造体です。プリセットから始めて、高さ、余白、色、角丸、太さなど、どのフィールドも変えられます。
- **ライトとダーク。** 1 つのテーマに両方のカラーモードが入っていて、使いたい方を各コンポーネントに渡します。

## コンポーネントの呼び出し方

どのコンポーネントも同じ形です：`render(ui, ..., style, options)`。style は見た目を、options は無効化やスクリーンリーダーでの名前などの振る舞いを決めます。

```rust
use egui_component::components::button;

if button::render(ui, "Save", button::Style::new_solid_md(theme), Default::default()).clicked() {
    save();
}
```

`theme` は `&Theme`、つまりアプリのテーマのカラーモードの 1 つです。どこから来るかは[テーマ](theming.md)で説明します。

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
