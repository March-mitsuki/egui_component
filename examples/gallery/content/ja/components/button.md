---
title: Button
description: 操作を実行するボタン。4 つのバリアントと 4 つのサイズがあり、無効状態と読み込み中の状態、左右どちらかのアイコンに対応します。
---

<x-demo of="Component::Button" />

## サイズ

`xs` から `lg` までの 4 サイズ。同じサイズの入力やセレクトと高さがそろいます。

<x-demo of="Component::Button" example="sizes" />

## アイコン付き

アイコンはテキストのどちら側にも置けます。

<x-demo of="Component::Button" example="icons" />

## 状態

無効なボタンは `ui.add_enabled(false, ..)` で追加し、`.loading(true)` でスピナーを出します。どちらもスタイルの一部ではないので、1 つの `ButtonStyle` をどの状態でも使えます。

<x-demo of="Component::Button" example="states" />

## バリアント

`ButtonStyle::from_theme` はバリアント、サイズ、省略できるカラースケールを取ります。既定はニュートラルなグレーで、`colors.red` のようなテーマのスケールを渡すとその色になります：

```rust
let solid = ButtonStyle::from_theme(ui, ButtonVariant::Solid, None, ButtonSize::Md);
let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
let red = theme::current(ui).colors.red;
let danger = ButtonStyle::from_theme(ui, ButtonVariant::Solid, Some(red), ButtonSize::Md);
```

> [!TIP]
> `ButtonStyle` が決めるのは見た目だけです。`palette` が色、`metrics` がサイズです。文字、アイコン、読み込み中の状態、スクリーンリーダーが読み上げる名前は `Button` で設定します。

<x-api of="button" />
