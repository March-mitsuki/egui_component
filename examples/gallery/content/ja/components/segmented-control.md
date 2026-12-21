---
title: Segmented Control
description: コンパクトなグループから一つの項目を選択します。
---

<x-demo of="Component::SegmentedControl" />

## カラー

`SegmentedControlStyle::builder().color(colors.green).build(ui)` はテーマの任意のカラースケールを使えます。その `selected` と `unselected` フィールドはまるごとの `ButtonStyle` で、選択肢のそれぞれの状態での見た目です。

<x-demo of="Component::SegmentedControl" example="colors" />

## アイコン

`Choice::new(value, label).icon(icon)` はテキストの前にアイコンを表示し、`Choice::icon_only(value, icon, label)` はアイコンだけの正方形を表示して、スクリーンリーダーは `label` で読み上げます。どちらもテキストの選択肢と 1 つのグループに混在でき、`(value, label)` の組もそのまま使えます。

<x-demo of="Component::SegmentedControl" example="icons" />

<x-api of="segmented_control" />
