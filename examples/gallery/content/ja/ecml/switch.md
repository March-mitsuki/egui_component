---
title: switch
description: 設定をその場でオン・オフします。
---

<x-ecml of="switch" />

## 使い方

`switch` は `e-model` で `bool` の `model` を編集し、`size`（`sm`、`md`、`lg`）、`color`（`$theme.colors.green` のようなカラースケール。既定は `primary`）、`disabled` を受け付け、いずれもコロンを付けても使えます。

`switch` はテキストを描画しないので、`aria_label` でスクリーンリーダー向けの名前を付けてください。補間も使えます。

<x-attrs of="switch" />
