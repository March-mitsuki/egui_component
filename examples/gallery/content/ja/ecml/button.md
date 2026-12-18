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

<x-attrs of="button" />
