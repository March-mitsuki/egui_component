---
title: card
description: 関連する内容をまとめるサーフェス。
---

<x-ecml of="card" />

## 使い方

`card` は Rust の `card` コンポーネントのテーマ付きフレームで子要素を囲みます。余白、角丸、背景、枠線はテーマで決まります。`size` は `sm`、`md`（既定）、`lg` で、コロンを付けると `:size="enabled ? 'lg' : 'sm'"` のような式も使えます。

`card` は子要素を上から下に並べます。間隔や別の方向が必要なら中に `layout` を入れ子にします。ブロック要素のように、縦方向の親の中では利用できる幅いっぱいに広がり、横方向の行の中では内容に合わせた幅になります。

`id` を付けた `card` は `response` を Rust 側の `View::response` に渡し、その `rect` はカード全体です。

<x-attrs of="card" />
