---
title: navigation
description: サイドバーや目次のリンク。現在の項目を示します。
---

<x-ecml of="navigation" />

## 使い方

`navigation` は Rust の `navigation` コンポーネントでナビゲーション項目の一覧を描画します。全体はナビゲーションのランドマークで、スクリーンリーダーは必須の `aria_label` をその名前として読み上げます。中の `<nav_item>` はそれぞれ幅いっぱいの 1 行で、テキストを名前とするリンクとして読み上げられます。

`e-model` は [select](select.md) と同じく `String` の model を受け付けます。`value` が model と等しい項目が現在の項目で、ほかの項目をクリックするとその value を書き込みます。ルーティングは model の Rust の setter で行います。`current_kind` は現在の項目の読み上げ方で、サイドバーなら `page`（既定）、目次なら `location`、手順なら `step` です。

`<nav_item>` は [select の選択肢](select.md)と同じ規則に従います。`value` または `:value`、テキストがラベル、`e-for` と `e-if`、項目をまとめる `<template>` が使えます。項目にはテキストが必要です。セクションの見出しは項目ではありません。例のように、見出しを `<text>` で書き、セクションごとに `navigation` を 1 つずつ置いて、同じ model を共有します。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になります。色は `$theme` の色、長さは `f32`、`radius` は `u8` です。項目のテキストは `text.` の下で `<text>` の属性を受け付けます: `text.size`、`text.font_weight`、`text.color`、`text.font_family`。

どのフィールドもコロンを付けて式を書けます。`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
height
padding
radius
selected_background
hover_background
selected_hover_background
selected_color
```
