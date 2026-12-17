---
title: dialog
description: ページの上に重なるモーダルウィンドウ。bool の model で開きます。
---

<x-ecml of="dialog" />

## 使い方

`dialog` は Rust の `dialog` コンポーネントで中央にモーダルを描画します。`e-model` は開閉を表す `bool` を受け取ります。

閉じる要求（Escape、背景のクリック、ヘッダーの閉じるボタン、`$close`）はすべてそこに `false` を書き込むので、`false` を無視する setter でダイアログを開いたままにできます（未保存の変更があるときなど）。

`title` は標準のヘッダーを描画し、スクリーンリーダー向けにダイアログの名前になります。`close_aria_label` は閉じるボタンの名前です。子要素は本文で、ダイアログが画面の高さに達するとスクロールします。`<template #footer>` には操作ボタンを置きます。

`<template #header>` は `title` の代わりになり、そのときは `aria_label` でダイアログに名前を付けます。`@click="$close"`（または任意のハンドラー属性）は描画されているダイアログを閉じ、`$close` は `fn()` プロパティにも渡せます。

`width` と `height` はサイズ（`none` で内容に合わせる）、`close_on_escape` と `close_on_backdrop`（既定 `true`）はそれぞれの閉じ方を無効にし、`backdrop_color` と `frame`.*（`frame` の属性）でスタイルを設定します。

書かれた位置には場所を取りません。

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
