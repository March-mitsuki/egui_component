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

<x-attrs of="select" />

<x-attrs of="choice" heading="`<choice>` の属性" />
