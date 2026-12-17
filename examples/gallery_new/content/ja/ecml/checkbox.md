---
title: checkbox
description: 1 つのオプションをオン・オフします。ラベルも付けられます。
---

<x-ecml of="checkbox" />

## 使い方

`checkbox` は `e-model` で `bool` の `model` を編集し、`size`（`sm`、`md`、`lg`）、`color`（カラースケール。既定は `primary`）、`disabled`、`indeterminate` を受け付け、いずれもコロンを付けても使えます。

`indeterminate` は一部だけ選択されたグループを横線で示します。HTML と同じく値は変わらず、クリックするとチェックされます。要素内のテキストはラベルになり、補間も使えます。テキストがない場合はボックスだけを描画します。

`aria_label` はラベルの代わりにスクリーンリーダー向けの名前を付けます。たとえばテキストのない行のボックスに `todo` のタイトルで名前を付けられます。[動的スタイル](dynamic-styling.md)のデモを参照してください。

`label_style.size`、`font_weight`、`color`、`underline`、`strikethrough`、`font_family` は `text` と同じ値でテキストのスタイルを設定します。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
box_size
corner_radius (.nw, .ne, .sw, .se)
checked_bg
border_color
check_color
gap
```
