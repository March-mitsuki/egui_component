---
title: icon_button
description: アイコンだけの正方形のボタン。スクリーンリーダー向けの名前を持ちます。
---

<x-ecml of="icon_button" />

## 使い方

`icon_button` は Rust の `icon_button` コンポーネントでアイコンだけを描画します。`:icon` は必須で、`.bind` で登録したアイコンか、2 つから選ぶ `cond ? a : b` を受け付けます。

ボタンに見えるテキストがないため `aria_label` も必須で、補間も使えます。`size`（`xs`、`sm`、`md`、`lg`）、`variant`（`solid`、`surface`、`outline`、`ghost`）、`color`（`$theme.colors.red` のようなカラースケール。

既定は `primary`）、`@click` を受け付け、いずれもコロンを付けても使えます。ポインタが乗ったときやキーボードフォーカスがあるときに名前を表示するには、[tooltip](tooltip.md) で包みます。

<x-attrs of="icon_button" />
