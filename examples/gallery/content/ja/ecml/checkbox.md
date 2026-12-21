---
title: checkbox
description: 1 つのオプションをオン・オフします。ラベルも付けられます。
---

<x-ecml of="checkbox" />

## 使い方

`checkbox` は `e-model` で `bool` の `model` を編集し、`size`（`sm`、`md`、`lg`）、`color`（カラースケール。既定は `primary`）、`disabled`、`indeterminate` を受け付け、いずれもコロンを付けても使えます。

`indeterminate` は一部だけ選択されたグループを横線で示します。HTML と同じく値は変わらず、クリックするとチェックされます。要素内のテキストはラベルになり、補間も使えます。テキストがない場合はボックスだけを描画します。

`aria_label` はラベルの代わりにスクリーンリーダー向けの名前を付けます。たとえばテキストのない行のボックスに `todo` のタイトルで名前を付けられます。[動的スタイル](dynamic-styling.md)のデモを参照してください。

`label_style.size`、`font.weight`、`color`、`underline`、`strikethrough`、`font.family` は `text` と同じ値でテキストのスタイルを設定します。

<x-attrs of="checkbox" />
