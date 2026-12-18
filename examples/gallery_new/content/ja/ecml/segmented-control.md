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

<x-attrs of="segmented_control" />

<x-attrs of="choice" heading="`<choice>` の属性" />
