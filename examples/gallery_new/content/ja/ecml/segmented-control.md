---
title: segmented_control
description: 並んだいくつかの選択肢から 1 つを選びます。
---

<x-ecml of="segmented_control" />

## 使い方

`segmented_control` は Rust の `segmented_control` コンポーネントで、`e-model` の `String` の `model` を編集します。`<choice value="...">` がそれぞれ 1 つの選択肢です。

選ぶとその `value` が `model` に書き込まれ、要素内のテキストがラベルになります。ラベルは補間に対応しています。`value` は重複できません。`choice` の規則は `select` のページを参照してください。

`e-for` で繰り返し、`e-if` で条件付きにし、`<template>` でまとめることができます。`model` がどの `value` とも一致しない場合は何も選択されません。グループ全体が 1 つの Tab 停止位置で、矢印キーで選択を移動します。

`disabled` と `:disabled` で無効にできます。

選択肢にはアイコンを付けられます。`:icon` は `.bind` で登録したアイコン（`icon::lucide::HOUSE` など）か、2 つから選ぶ `cond ? a : b` を受け取り、テキストの前に表示します。アイコンがあってテキストのない選択肢はアイコンだけの正方形になり、スクリーンリーダーが読む `aria_label` が必要です。あるパスでアイコンが `none` のときは、そのラベルをテキストとして表示します。

アイコンのみ、アイコンとテキスト、テキストのみの選択肢は 1 つのグループに混在できます。テキストのある選択肢はテキストが名前になるので `aria_label` は受け付けず、`select` の選択肢はアイコンを受け付けません。

`color` はインジケーターの色スケール（`$theme.colors.red` など、既定は primary）です。`animation` はインジケーターが新しい選択肢へ動く方法で、`smooth`、`snappy`（既定）、`bouncy`、またはすぐに移動する `none` です。どちらもコロンを付けて式を書けます。選択肢は溝の上に並び、溝は下の `track_*` フィールドで設定します。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8`、フォントの太さは `<text>` と同じく `medium` や `bold` などの名前です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
selected.padding_x
selected.height
selected.corner_radius (.nw, .ne, .sw, .se)
selected.text_size
selected.font_weight
selected.icon_size
selected.gap
selected.content_align
selected.palette.normal_bg
selected.palette.hover_bg
selected.palette.active_bg
selected.palette.text_color
selected.palette.stroke.width
selected.palette.stroke.color
unselected.padding_x
unselected.height
unselected.corner_radius (.nw, .ne, .sw, .se)
unselected.text_size
unselected.font_weight
unselected.icon_size
unselected.gap
unselected.content_align
unselected.palette.normal_bg
unselected.palette.hover_bg
unselected.palette.active_bg
unselected.palette.text_color
unselected.palette.stroke.width
unselected.palette.stroke.color
track_fill
track_stroke.width
track_stroke.color
track_corner_radius (.nw, .ne, .sw, .se)
track_padding
gap
```
