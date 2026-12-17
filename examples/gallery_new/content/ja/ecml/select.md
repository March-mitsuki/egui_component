---
title: select
description: コントロールの下に開くリストから 1 つを選びます。
---

<x-ecml of="select" />

## 使い方

`select` は Rust の `select` コンポーネントで、`e-model` の `String` または `Option<String>` の `model` を編集します。選択肢は `segmented_control` と同じく `<choice>` で書きます。

`value` は選んだときに書き込まれる値で、テキストがラベルです。`choice` は `Vue` の `<option v-for>` のように `e-for` で繰り返し、`:value` でその行の値を使えます。`e-if` で条件付きにしたり、`<template>` でまとめたりもできます。

トリガーには選んだ選択肢のラベルが表示され、`model` がどの選択肢とも一致しないか `None` のときは `placeholder` が表示されます。

`size`、`color`、`width`、`popup_max_height` で見た目を、`disabled` と `is_invalid` で状態を設定し、`aria_label` でスクリーンリーダー向けの名前を付けます。定数の `value` の重複は読み込み時にエラーになります。

ループで生じた重複は描画時に報告され、最初のものだけが残ります。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
height
padding_x
corner_radius (.nw, .ne, .sw, .se)
text_size
icon_size
gap
palette.normal_bg
palette.hover_bg
palette.focus_bg
palette.text_color
palette.placeholder_color
palette.border_stroke.width
palette.border_stroke.color
palette.hover_stroke.width
palette.hover_stroke.color
palette.focus_stroke.width
palette.focus_stroke.color
palette.invalid_stroke.width
palette.invalid_stroke.color
arrow_icon_size
arrow_icon_color
popup_gap
popup_frame.inner_margin (.left, .right, .top, .bottom)
popup_frame.outer_margin (.left, .right, .top, .bottom)
popup_frame.fill
popup_frame.stroke.width
popup_frame.stroke.color
popup_frame.corner_radius (.nw, .ne, .sw, .se)
```
