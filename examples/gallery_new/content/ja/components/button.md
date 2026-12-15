---
title: Button
description: 操作を実行するボタン。4 つのバリアントと 3 つのサイズがあり、無効状態と読み込み中の状態、左右どちらかのアイコンに対応します。
---

<x-demo of="Component::Button" />

## サイズ

`xs` から `lg` までの 4 サイズ。同じサイズの入力やセレクトと高さがそろいます。

<x-demo of="Component::Button" example="sizes" />

## アイコン付き

アイコンはテキストのどちら側にも置けます。

<x-demo of="Component::Button" example="icons" />

## 状態

無効と読み込み中は `Options` で指定するので、一つの `Style` をどの状態でも使えます。

<x-demo of="Component::Button" example="states" />

## バリアント

どのバリアントにも `xs`、`sm`、`md`、`lg` のプリセットがあります。既定はニュートラルなグレーで、`new_solid_md_color(theme, theme.colors.primary)` のような `_color` 付きのプリセットはテーマのカラースケールを使います。

```rust
let solid = button::Style::new_solid_md(theme);
let outline = button::Style::new_outline_md(theme);
let quiet = button::Style::new_ghost_sm(theme);
```

> [!TIP]
> `Style` が決めるのは見た目だけです。状態とスクリーンリーダーが読み上げる名前は `Options` に入れるので、読み込み中・無効・通常のどれでも同じ `Style` を使えます。

## Options

| フィールド | 型 | 説明 |
| --- | --- | --- |
| `state` | `ButtonState` | `None`、`Disable`、`Loading` のいずれか |
| `spinner_side` | `Side` | `Start`（既定）または `End`：読み込みスピナーが置き換えるアイコンの側 |
| `aria_label` | `Option<&str>` | スクリーンリーダーが読み上げる名前。既定はボタンの文字 |
