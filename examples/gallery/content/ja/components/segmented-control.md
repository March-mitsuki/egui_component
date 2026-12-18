---
title: Segmented Control
description: コンパクトなグループから一つの項目を選択します。
---

<x-demo of="Component::SegmentedControl" />

## カラー

`Style::new_color` はテーマの任意のカラースケールを使えます。

<x-demo of="Component::SegmentedControl" example="colors" />

## アイコン

`Choice::new(value, label).icon(icon)` はテキストの前にアイコンを表示し、`Choice::icon_only(value, icon, label)` はアイコンだけの正方形を表示して、スクリーンリーダーは `label` で読み上げます。どちらもテキストの選択肢と 1 つのグループに混在でき、`(value, label)` の組もそのまま使えます。

<x-demo of="Component::SegmentedControl" example="icons" />

<x-api of="segmented_control" />
