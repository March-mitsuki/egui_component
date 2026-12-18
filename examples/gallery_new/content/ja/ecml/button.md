---
title: button
description: アクションを開始します。サイズ、バリアント、色、アイコン、読み込み状態。
---

<x-ecml of="button" />

## 使い方

`button` は `size`（`xs`、`sm`、`md`、`lg`）、`variant`（`solid`、`surface`、`outline`、`ghost`）、`width`、`disabled`、`loading`、`@click` を受け付けます。`:disabled` は登録済みの `bool` を読み取り、`!` で反転できます。

リテラルの `disabled="true"` は `:disabled` と併用できません。`loading` のボタンはスピナーを表示し、クリックには反応しませんが、キーボードフォーカスは保ちます。`disabled` と両方が `true` の場合は `disabled` が優先されます。

`color` は `$theme.colors.red` のようなカラースケールを受け付けます（既定は `primary`）。`size`、`variant`、`color`、`loading` はコロンを付けても使えます。[動的スタイル](dynamic-styling.md)を参照してください。ラベルは補間に対応しています。

`:icon_left` と `:icon_right` は、`.bind` で登録したアイコン（`icon::lucide::HEART` など）か、2 つから選ぶ `cond ? a : b` を受け付けます。アイコンだけのボタンには `aria_label` が必要です。

`aria_label` はスクリーンリーダー向けの名前としてラベルを置き換え、補間も使えます。そのため、複数の Delete ボタンに行ごとの名前を付けられます。[動的スタイル](dynamic-styling.md)のデモを参照してください。ポインタが乗ったときやキーボードフォーカスがあるときにツールチップを表示するには、ボタンを [tooltip](tooltip.md) で包みます。

補間とコロンにも対応しています。

## スタイルフィールド

コンポーネントの Rust `Style` の各フィールドは、フィールドのパスを名前とする属性になり、`size`、`variant`、`color` が作るプリセットの上に適用されます。

`Stroke` は `.width` と `.color`、`corner_radius` と余白は全体または一部（`.nw` や `.left` など）で書き、一部の指定が全体より優先されます。色は `$theme` の色、長さは `f32`、角丸は `u8`、余白は `i8`、フォントの太さは `<text>` と同じく `medium` や `bold` などの名前です。どのフィールドもコロンを付けて式を書けます。

`focus_ring` はテーマに任せます。このタグが受け付けるもの:

```text
padding_x
height
corner_radius (.nw, .ne, .sw, .se)
text_size
font_weight
icon_size
gap
content_align
palette.normal_bg
palette.hover_bg
palette.active_bg
palette.text_color
palette.stroke.width
palette.stroke.color
```
