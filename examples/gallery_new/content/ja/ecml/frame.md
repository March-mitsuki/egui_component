---
title: frame
description: egui の Frame：子要素の周りの余白、塗り、線、角丸。
---

<x-ecml of="frame" />

## 使い方

`frame` は `egui::Frame` で子要素を囲み、`Frame` のフィールドだけを受け付けます。各フィールドの既定値は `Frame::new()` と同じで、余白・塗り・枠線・角丸はありません。

`inner_margin` と `outer_margin` は 4 辺すべてを設定し、`.left`、`.right`、`.top`、`.bottom` で 1 辺ずつ上書きできます。egui の `Margin` が `i8` を使うため、値は -128 から 127 の整数です。

`fill` と `stroke.color` には `$theme` の色のパスを書き、コロンを付けると `:fill="enabled ? $theme.colors.primary.l1 : $theme.colors.gray.l1"` のような式も使えます。

`stroke.width` は `1.0` のような 0 以上の `f32` です。各フィールドはコロン付きの式も受け付けるので、余白を `i8` の binding から設定できます。egui と同じく、枠線の幅は外側と内側の余白の間に入り、余白に含まれます。

`corner_radius` は 4 隅すべての角丸を設定し、`.nw`、`.ne`、`.sw`、`.se` で 1 隅ずつ上書きできます（0 から 255）。`frame` は自分のレイアウトを持たず、子要素は親のレイアウトを引き継ぐので、`left_to_right` の行の中では左から右に並びます。

方向や間隔を変えるには、Rust で `Frame::show(ui, |ui| ui.with_layout(...))` と書くのと同じように中に `layout` を入れ子にします。`frame` は `main_dir` などのレイアウト属性を受け付けません。

`id` を付けた `frame` は `response` を Rust 側の `View::response` に渡し、その `rect` は外側の余白を含むフレーム全体です。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
inner_margin (.left, .right, .top, .bottom)
outer_margin (.left, .right, .top, .bottom)
fill
stroke.width
stroke.color
corner_radius (.nw, .ne, .sw, .se)
```
