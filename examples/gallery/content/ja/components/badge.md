---
title: Badge
description: 状態や件数、バージョンを示す小さな角丸ラベル。3 つのバリアントと 1 つのサイズで、アイコン、読み込みスピナー、テーマカラーに対応します。
---

<x-demo of="Component::Badge" />

## アイコン付き

アイコンはテキストのどちら側にも置けます。

<x-demo of="Component::Badge" example="icons" />

## 読み込み中

読み込み中の badge は、その側のアイコンの代わりにスピナーを表示します（既定は先頭）。スクリーンリーダーにはビジー状態として伝わります。

<x-demo of="Component::Badge" example="loading" />

## カラー

`_color` 付きのプリセット（`new_surface_color(theme, theme.colors.blue)` など）は、テーマのカラースケールを使います。

<x-demo of="Component::Badge" example="colors" />

> [!TIP]
> Badge のサイズは 1 つだけです。別のサイズが必要なときはフィールドを変えます。例：
> `badge::Style::new_outline(theme).height(24.0).text_size(14.0)`。

<x-api of="badge" />
