---
title: Animation
description: 目標が変わっても速度を保つスプリングアニメーション。どのフレームレートでも同じ動きです。
---

スプリングは本物のばねのように値を目標へ動かします。滑らかに加速と減速をし、少し行き過ぎることもあります。途中で目標が変わっても、最初からやり直さず今の速度を保ちます。コンポーネントでは、セグメントコントロールのインジケーターと toast の積み重ねに使っています。

<x-demo of="Component::Animation" />

## 値を動かす

`animation::animate` は egui の `Context::animate_value_with_time` と同じ使い方です。毎フレーム目標を渡して呼ぶと、このフレームの値を返します。位置と速度は egui のメモリーに id ごとに保存され、値が止まるまで再描画を求めます：

```rust
use egui_component::animation::{Spring, animate};

let x = animate(ui.ctx(), ui.scope_id().with("panel"), if open { 240.0 } else { 0.0 }, Spring::SNAPPY);
```

最初の呼び出しは目標から始まるので、画面が出たときに何かが動くことはありません。`animate_pos2`、`animate_vec2`、`animate_rect` は点、ベクトル、矩形に同じことをします。

`animation::set` は値をその場所へすぐに置いて静止させ、次の `animate` はそこから動かします。ポインターでドラッグしている間のように、別のものが値を動かしているときに使います。離すと、その場所から目標へ滑ります。`set_pos2`、`set_vec2`、`set_rect` は上の関数に対応します。

## スプリング

`Spring` は硬さ、減衰、質量でできています。ほとんどの用途は 3 つのプリセットで足ります：

- `Spring::SMOOTH`：行き過ぎない。
- `Spring::SNAPPY`：少し行き過ぎる。コンポーネントの既定です。
- `Spring::BOUNCY`：はっきり弾む。

`Spring::new(duration, bounce)` は、落ち着くまでの秒数と -1 から 1 の弾み具合からスプリングを作ります。SwiftUI や Motion と同じです。

## 動きを自分で持つ

`SpringState` は値とその速度を持ちます。動きを egui のメモリーではなく自分の状態に置きたいときに使います。`step(spring, target, dt)` で 1 フレーム進め、`is_at_rest(target)` で再描画をやめる時がわかります。動きは少しずつ近似せず厳密に解くので、30 fps でも 144 fps でも同じに見えます。

## 1 回だけ、または繰り返し再生する

`animation::clock` は再生した秒数を数え、`Spring::at(time)`、`animation::segment`、`animation::keyframes` がそれを描く内容に変えます。使い方は[Path Animation](path-animation.md)を見てください。
