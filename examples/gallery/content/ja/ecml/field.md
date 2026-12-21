---
title: field
description: ラベル、コントロール、ヘルプまたはエラーのテキスト。
---

<x-ecml of="field" />

## 使い方

`field` は Rust の `field` コンポーネントで、ラベルと 1 つのコントロールを描画します。コントロールは `text_edit`、`select`、`slider`、`switch`、`checkbox`、`segmented_control`、または Rust ウィジェットです。

ラベルは HTML の `label` と同じくスクリーンリーダー向けにコントロールの名前になり、クリックするとコントロールにフォーカスするか、`switch` や `checkbox` を切り替えます。`field` の中の `segmented_control` はグループにも名前が付きます。

`label` は必須で、補間に対応します。`direction` は `horizontal`（既定、ラベルが左）か `vertical`（ラベルが上）です。`label_width` は横向きのラベルの幅です（既定 `120.0`）。

`label_style.size`、`font.weight`、`color`、`underline`、`strikethrough`、`truncate`、`font.family` は `text` と同じ値でラベルのスタイルを設定します。`checkbox` も `label_style`.* で自分のテキストを設定できます。

コントロールは常に描画されるので、`e-if` はコントロールではなく `field` に書きます。ECML に `class` はありません。スタイル付きの `field` を再利用するには、コンポーネントにまとめます。

<x-attrs of="field" />
