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

`BadgeStyle::from_theme(ui, BadgeVariant::Surface, Some(colors.blue))` は、テーマのカラースケールを使います。

<x-demo of="Component::Badge" example="colors" />

> [!TIP]
> バッジのサイズは 1 つだけです。別のサイズにするには、`BadgeStyle` の `height` や
> `text_size` などのフィールドを変えます。

<x-api of="badge" />
