---
title: scroll_area
description: 子要素が収まらないときにスクロールします。
---

<x-ecml of="scroll_area" />

## 使い方

子要素を囲むスクロール領域で、Rust の `scroll_area` コンポーネントに対応します。既定では枠も余白もありません（`Style::new`）。`with_frame` だけを書くとカードの枠を使います（`Style::new_with_frame`）。

`scroll_axes` は `vertical`、`horizontal`、`both` のいずれかです。`max_height` と `min_height` は `f32` の省略可能な属性なので、`none` も書けます。`max_height` を書かないと、残りの高さまで広がります。

`auto_shrink` は両方向を、`auto_shrink.x` と `auto_shrink.y` は片方向を設定し、既定はどちらも `true` です。

`inner_frame.inner_margin` は `frame` の `inner_margin` と同じく `i8` で内容の周りの余白を設定し、`.left`、`.right`、`.top`、`.bottom` で片側を設定します。

`outer_frame`.* は枠と背景を設定します（下の `Style` フィールドを参照）。子要素は上から下に並びます。別の向きにするには中に `layout` を書きます。`stick_to_bottom` は、ユーザーが上にスクロールするまで、内容が伸びても表示を一番下に保ちます。チャットに向いています。

中の `virtual_list` は一番下を表示し続けます。`Response` は毎フレーム同じ `id` なので、Rust のコードから `scroll_area::scroll_to_bottom(ctx, view.response("id").unwrap().id)` で一番下にスクロールできます。

たとえばボタンのハンドラから呼びます。スクロール位置は要素の `id` に従うので、`id` を付けるとテンプレートを変更しても位置が保たれます。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
outer_frame.inner_margin (.left, .right, .top, .bottom)
outer_frame.outer_margin (.left, .right, .top, .bottom)
outer_frame.fill
outer_frame.stroke.width
outer_frame.stroke.color
outer_frame.corner_radius (.nw, .ne, .sw, .se)
inner_frame.inner_margin (.left, .right, .top, .bottom)
inner_frame.outer_margin (.left, .right, .top, .bottom)
inner_frame.fill
inner_frame.stroke.width
inner_frame.stroke.color
inner_frame.corner_radius (.nw, .ne, .sw, .se)
```
