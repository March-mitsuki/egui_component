---
title: slider
description: ドラッグして範囲から数値を選びます。
---

<x-ecml of="slider" />

## 使い方

`slider` は Rust の `slider` コンポーネントで、`e-model` の `f32` の `model` を編集します。`min` と `max` は必須で、egui の `Slider::new` と同じく範囲になります。`f32` なので 0 ではなく `0.0` と書きます。

`step` は矢印キー 1 回の増分（ドラッグはこれに揃いません）、`width` は幅で、`disabled` と `aria_label` は他のコントロールと同じです。`slider` はイベントを発生させません。`switch` と同じく `model` に書き込むだけなので、値はテキスト補間で表示します。

定数の `max` が `min` より大きくない場合は読み込み時のエラーになります。binding の範囲がそうなった場合は描画時に報告され、スライダーは反応しなくなります。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
height
track_height
thumb_radius
track_color
fill_color
thumb_color
thumb_stroke.width
thumb_stroke.color
```
