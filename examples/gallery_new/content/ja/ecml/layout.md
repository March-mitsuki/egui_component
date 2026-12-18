---
title: layout
description: egui の Layout：子要素の方向、揃え、折り返し、間隔。
---

<x-ecml of="layout" />

## 使い方

`layout` は egui に直接対応します。属性は `egui::Layout` のフィールドと、`set_` を除いた `Ui` の setter です。`main_dir` は `top_down`（既定）、`bottom_up`、`left_to_right`、`right_to_left` です。

`right_to_left` のレイアウトは行の残りを使い、最初の子要素を右端に描くので、行の末尾に入れ子にするとボタンを行末に寄せられます。Tab の順序も右から左になります。`cross_align` と `main_align` は `min`（既定）、`center`、`max` です。

`main_wrap` は次の子要素が収まらないときに新しい行を始めます。`main_justify` と `cross_justify` は各子要素の枠を主軸または交差軸いっぱいに広げます。

egui と同じく `main_align` は `justify` された枠の中で子要素を動かすだけなので、`main_justify` と `main_align="center"` で 1 つの子要素は中央に置けますが、グループは中央に置けません。

egui の `Button` と同じく、ボタンは `justify` された枠いっぱいに広がり、テキストは自分のサイズを保ちます。

`width` と `height` は最小値と最大値の両方を設定し、`min_width` と `min_height` はレイアウトを広げるだけで、`max_width` と `max_height` は上限を決めます。

狭くなった領域の位置は親の `cross_align` で決まるので、親に `cross_align="center"` を書くとコンテンツの列を中央に置けます。`take_available_width` と `take_available_height` はその軸の残りを埋めます。

サイズと `item_spacing.x`、`item_spacing.y` は `8.0` のような 0 以上の `f32` の論理ポイントで、指定しない間隔の軸は親の `Ui` を継承します。`disabled` はすべての子要素を無効にし、`opacity`（`0.0` から `1.0`）は子要素を薄くします。

どの設定もそのレイアウトと子孫にだけ影響し、`bool`、サイズ、間隔、`opacity` はコロン付きの式も受け付けます。横方向のレイアウトはコントロール 1 つ分の高さから始まり、内容に合わせて伸びます。`layout` は子要素をスクロールやクリップしません。

子要素を持てるのは `layout`、`frame`、`template`、`card`、`slot`、読み込んだコンポーネントだけです。`id` を付けた `layout` は、`response`（割り当てられた領域を含む）を Rust 側の `View::response` に渡します。

<x-attrs of="layout" />
