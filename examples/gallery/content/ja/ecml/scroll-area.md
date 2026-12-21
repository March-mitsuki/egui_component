---
title: scroll_area
description: 子要素が収まらないときにスクロールします。
---

<x-ecml of="scroll_area" />

## 使い方

子要素を囲むスクロール領域で、Rust の `scroll_area` コンポーネントに対応します。既定では枠も余白もありません（`ScrollAreaStyle::builder().build(ui)`）。`framed` だけを書くとカードの枠を使います（`ScrollAreaStyle::builder().framed(true).build(ui)`）。

`scroll_axes` は `vertical`、`horizontal`、`both` のいずれかです。`max_height` と `min_height` は `f32` の省略可能な属性なので、`none` も書けます。`max_height` を書かないと、残りの高さまで広がります。

`auto_shrink` は両方向を、`auto_shrink.x` と `auto_shrink.y` は片方向を設定し、既定はどちらも `true` です。

`inner_frame.inner_margin` は `frame` の `inner_margin` と同じく `i8` で内容の周りの余白を設定し、`.left`、`.right`、`.top`、`.bottom` で片側を設定します。

`outer_frame`.* は枠と背景を設定します（下のスタイルのフィールドを参照）。子要素は上から下に並びます。別の向きにするには中に `layout` を書きます。`stick_to_bottom` は、ユーザーが上にスクロールするまで、内容が伸びても表示を一番下に保ちます。チャットに向いています。

中の `virtual_list` は一番下を表示し続けます。`Response` は毎フレーム同じ `id` なので、Rust のコードから `scroll_area::scroll_to_bottom(ctx, view.response("id").unwrap().id)` で一番下にスクロールできます。

たとえばボタンのハンドラから呼びます。スクロール位置は要素の `id` に従うので、`id` を付けるとテンプレートを変更しても位置が保たれます。

<x-attrs of="scroll_area" />
