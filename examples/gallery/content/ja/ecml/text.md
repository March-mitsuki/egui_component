---
title: text
description: サイズ、太さ、色、埋め込み値を持つテキスト。
---

<x-ecml of="text" />

## 使い方

`text` の `size` はテーマの文字サイズ（`xxs`、`xs`、`sm`、`md`、`lg`、`xl`。既定は `md`）または `heading`（大きく太字のプリセット）を受け付けます。

`font_weight` は `thin`、`extra_light`、`light`、`regular`、`medium`、`semi_bold`、`bold`、`extra_bold`、`black` を受け付け、プリセットの太さを上書きします。

`font_family` は `font::set_default` と同じフォント名で、読み込まれていないものは既定のフォントで描画します。二重波括弧の補間で、登録済みの `model` や binding を表示できます。前後の空白は取り除かれ、内部の空白は保持されます。

`color` は `$theme.colors.gray.l6` のようなテーマの色を受け付けます（既定はテキストの色）。`underline` と `strikethrough` はテキストの色で 1 ポイントの線を引きます。`truncate="true"` はテキストを 1 行に収め、末尾を省略記号にします。

テキストは既定で選択でき、`selectable="false"` で無効にできます。いずれも `:size` や `:truncate` のようにコロンを付けても使えます。[動的スタイル](dynamic-styling.md)を参照してください。

`@click` と `@double_click` は handler を実行し、egui の `clicked()` と `double_clicked()` に対応します。ブラウザと同じく、ダブルクリックの 2 回目のクリックでも `@double_click` より先に `@click` が発火します。

イベントのある `text` はクリックでき、テキストは決して選択できないため、`selectable` は書けません。Tab でフォーカスでき、Space や Enter で `@click` が発火します。ダブルクリックにはキーボード操作がないので、ボタンなど別の手段も用意してください。

<x-attrs of="text" />
