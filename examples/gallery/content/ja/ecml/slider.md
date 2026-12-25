---
title: slider
description: ドラッグして範囲から数値を選びます。
---

<x-ecml of="slider" />

## 使い方

`slider` は Rust の `slider` コンポーネントで、`e-model` の `f32` の `model` を編集します。`min` と `max` は必須で、egui の `Slider::new` と同じく範囲になります。`f32` なので 0 ではなく `0.0` と書きます。

`step` は値の刻みで、ドラッグでも矢印キーでも刻みに合った値だけを選べます、`width` は幅で、`disabled` と `aria_label` は他のコントロールと同じです。`slider` はイベントを発生させません。`switch` と同じく `model` に書き込むだけなので、値はテキスト補間で表示します。

定数の `max` が `min` より大きくない場合は読み込み時のエラーになります。binding の範囲がそうなった場合は描画時に報告され、スライダーは反応しなくなります。

<x-attrs of="slider" />
