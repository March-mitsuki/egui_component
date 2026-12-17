---
title: card
description: 関連する内容をまとめるサーフェス。
---

<x-ecml of="card" />

## 使い方

`card` は Rust の `card` コンポーネントのテーマ付きフレームで子要素を囲みます。余白、角丸、背景、枠線はテーマで決まります。`size` は `sm`、`md`（既定）、`lg` で、コロンを付けると `:size="enabled ? 'lg' : 'sm'"` のような式も使えます。

`card` は子要素を上から下に並べます。間隔や別の方向が必要なら中に `layout` を入れ子にします。ブロック要素のように、縦方向の親の中では利用できる幅いっぱいに広がり、横方向の行の中では内容に合わせた幅になります。

`id` を付けた `card` は `response` を Rust 側の `View::response` に渡し、その `rect` はカード全体です。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
frame.inner_margin (.left, .right, .top, .bottom)
frame.outer_margin (.left, .right, .top, .bottom)
frame.fill
frame.stroke.width
frame.stroke.color
frame.corner_radius (.nw, .ne, .sw, .se)
```
