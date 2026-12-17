---
title: icon_button
description: アイコンだけの正方形のボタン。スクリーンリーダー向けの名前を持ちます。
---

<x-ecml of="icon_button" />

## 使い方

`icon_button` は Rust の `icon_button` コンポーネントでアイコンだけを描画します。`:icon` は必須で、`.bind` で登録したアイコンか、2 つから選ぶ `cond ? a : b` を受け付けます。

ボタンに見えるテキストがないため `aria_label` も必須で、補間も使えます。`size`（`xs`、`sm`、`md`、`lg`）、`variant`（`solid`、`surface`、`outline`、`ghost`）、`color`（`$theme.colors.red` のようなカラースケール。

既定は `primary`）、`tooltip`、`@click` を受け付け、いずれもコロンを付けても使えます。`tooltip` はポインタが乗っているときやキーボードフォーカスがあるときにテキストを表示し、Escape で隠れます。`button` も `tooltip` を受け付けます。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
width
height
icon_size
corner_radius (.nw, .ne, .sw, .se)
palette.normal_bg
palette.hover_bg
palette.active_bg
palette.text_color
palette.stroke.width
palette.stroke.color
```
