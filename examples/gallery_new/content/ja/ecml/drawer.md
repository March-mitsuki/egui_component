---
title: drawer
description: ウィンドウの端からスライドして現れるパネル。
---

<x-ecml of="drawer" />

## 使い方

`drawer` は Rust の `drawer` コンポーネントで横からパネルをスライドさせ、閉じるときもアニメーションします。使い方は `dialog` と同じです。`e-model` で開き、閉じる要求はすべて `false` を書き込みます。

`title`、または #`header` と `aria_label` で名前を付けます。子要素はスクロールする本文で、`<template #footer>` は下端に固定されます。

`$close`、`close_on_escape`、`close_on_backdrop`、`close_aria_label`、`backdrop_color`、`frame`.* は `dialog` と同じです。

`side` は `left` か `right`（既定）、`width` はパネルの幅、`animation_duration` はスライドの秒数です（`0.0` でアニメーションなし）。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8` です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
frame.inner_margin (.left, .right, .top, .bottom)
frame.outer_margin (.left, .right, .top, .bottom)
frame.fill
frame.stroke.width
frame.stroke.color
frame.corner_radius (.nw, .ne, .sw, .se)
```
