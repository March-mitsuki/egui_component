---
title: グリッドレイアウト
description: ユーザーが動かし、サイズを変えられるパネルのグリッド。
---

`egcpkg_grid_layout` は幅を列に分け、各パネルがいくつかのマスを占めます。ユーザーがパネルを動かしたりサイズを変えたりすると、ほかのパネルが場所を空けます。react-grid-layout と同じような使い心地です。

<x-package of="grid_layout" />

## 追加する

```sh
cargo add egcpkg_grid_layout
```

## 構成

| 部品 | Rust | ECML |
| --- | --- | --- |
| グリッド | `GridLayout` | `<GridLayout>` |
| パネル。キーで区別する | `GridItem` | `<GridItem>` |
| パネルのうち、ドラッグを始められる部分 | `handle` | `<GridHandle>` |
| 各パネルの位置 | `Layout` | `String` に入れた JSON |

## 知っておくこと

- **レイアウトの保存はアプリの役目です。** `layout.to_json()` と `Layout::from_json` でテキストと相互に変換できます。変わるのはユーザーが手を離したときだけで、`changed` でわかります。
- **列の数はいつでも変えられます。** たとえばウィンドウの幅に合わせられます。入りきらないパネルは積み重なり、場所ができれば元の位置に戻ります。
- **パネルは上の空きに詰められます。** `Compact::None` なら置いた場所にとどまります。
- **パネルに制限を付けられます。** `min_size` と `max_size` を設定したり、移動やサイズ変更を禁止したりできます。
- **パネルは枠を描きません。** 中に `Card` でも何でも置けます。

## ECML から使う

`layout` は文字列です。空で始めると、パネルは順番に並びます：

<x-ecml of="grid_layout" />

すべてのオプションは [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_grid_layout) にあります。
