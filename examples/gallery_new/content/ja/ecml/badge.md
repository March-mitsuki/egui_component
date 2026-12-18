---
title: badge
description: 状態や件数を示す短いラベル。バリアント、色、アイコン、読み込み中の表示。
---

<x-ecml of="badge" />

## 使い方

`badge` は Rust の `badge` コンポーネントで小さな角丸のラベルを描画します。テキストはタグの中身で、補間に対応しています。バッジは通常は表示だけのものですが、`@click` を書くと avatar と同じくボタンになり、Tab で移動でき、スクリーンリーダーもボタンとして読み上げます。

`variant` は `solid`、`surface`、`outline` のいずれか（既定は `solid`）、`color` は `$theme.colors.green` のようなカラースケールを受け付けます（既定は `primary`）。`:icon_left` と `:icon_right` は、`.bind` で登録したアイコンか、2 つから選ぶ `cond ? a : b` を受け付けます。アイコンだけのバッジには `aria_label` が必要です。

`loading` はバッジの中にスピナーを表示します。既定では先頭、`spinner_side="end"` なら末尾です。`aria_label` はスクリーンリーダー向けの名前としてテキストを置き換え、補間も使えます。`variant`、`color`、`loading`、`spinner_side`、`aria_label` はコロンを付けても使えます。[動的スタイル](dynamic-styling.md)を参照してください。

<x-attrs of="badge" />
