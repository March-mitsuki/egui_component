---
title: progress
description: タスクの進み具合を示すバー。
---

<x-ecml of="progress" />

## 使い方

`progress` は Rust の `progress` コンポーネントでバーを描画します。`value` は `0.0` から `1.0` の `f32` で、リテラルかバインディングです。比率は Rust で計算します。`value` がない場合は不確定のバーになり、アニメーションします。

egui の `ProgressBar` と同じく利用できる幅いっぱいに広がり、`width` で幅を制限し、`height` で太さを決めます。`aria_label` はスクリーンリーダー向けの名前を付け、パーセンテージと一緒に読み上げられます。

<x-attrs of="progress" />
