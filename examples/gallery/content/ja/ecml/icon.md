---
title: icon
description: Lucide アイコンや任意の画像。サイズと色はテーマから。
---

<x-ecml of="icon" />

## 使い方

`icon` は Rust の `icon` コンポーネントで画像を描画します。`:icon` は必須で、`.bind` で登録したアイコンか `cond ? a : b` を受け付けます。

`box_size` は占める領域、`icon_size` は描画する画像の大きさで、どちらも `f32` です（既定はテーマの `md` テキストサイズ）。`color` は `$theme.colors.fg.subtle` のようなテーマカラーを受け付けます。

`aria_label` で名前を付けない限り、アイコンは装飾として扱われ、スクリーンリーダーには読まれません。背景を付けるには `frame` で囲みます。

<x-attrs of="icon" />
