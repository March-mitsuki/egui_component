---
title: avatar
description: 円の中の画像、イニシャル、アイコン。
---

<x-ecml of="avatar" />

## 使い方

`avatar` は Rust の `avatar` コンポーネントで人物の丸い画像を描画します。`name` は必須で、スクリーンリーダーが読み上げる名前です。`image` の読み込みが終わるまで、または画像を読み込めない場合は、その最初の文字を描画します。

`image` は省略でき、egui のローダーが読める任意の画像 `URI` を受け付けます。たとえば `egui_extras` の `http` feature を有効にすると `https://` が使えます。

`size` は `sm`、`md`、`lg`（既定は `md`）で、`fill` と `text_color` はテーマカラーを受け付けます。`avatar` は通常は画像ですが、`@click` で処理するとボタンになり、Tab でフォーカスできます。

すべての属性はコロン付きでも書けるので、リストの各行にそれぞれの画像と名前を表示できます。

<x-attrs of="avatar" />
