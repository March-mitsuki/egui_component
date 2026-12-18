---
title: ECML
description: 実行中に再読み込みできるテンプレートで UI を記述し、状態は Rust に置きます。
---

ECML（egui_component Markup Language）は UI をテンプレートで記述し、このライブラリのコンポーネントをそのままタグとして使います。状態は Rust が持ち、ユーザーの操作も Rust が処理し、`View` がテンプレートを任意の egui `Ui` に描画します。

```ecml
<layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
    <text_edit id="name" e-model="name" placeholder="Your name" />
    <button :disabled="!can_save" @click="save">Save</button>
</layout>
```

## なぜ使うのか

egui では UI の変更はすべて Rust コードの変更なので、コンパイルと再起動が必要で、アプリの状態も失われます。ECML ならテンプレートを編集して保存するだけで、実行中のアプリが次のフレームで変更を反映し、状態もそのまま残ります。

- **主導権は Rust に。** テンプレートから届くのは Rust が登録した値、ハンドラー、リストだけで、スクリプトはありません。
- **タグがそのままコンポーネント。** 属性は各コンポーネントのビルダーのメソッドと、`ButtonStyle` のようなスタイルの構造体のフィールドです。
- **エラーがわかりやすい。** 間違いはファイル、行、列とともに報告され、最後に正しかった UI が画面に残ります。

> [!WARNING]
> ECML はまだ初期段階で、構文と API はバージョン間で変わることがあります。

<x-actions primary="はじめる" primary_href="../ecml/quick-start.md" secondary="詳しく見る" secondary_href="../ecml/introduction.md" />
