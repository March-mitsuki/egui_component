---
title: ドラッグ＆ドロップ
description: コンテンツをドラッグし、領域に落とし、リストを並べ替えます。
---

`egcpkg_dnd` は、コンテンツをドラッグできるようにし、それを受け取る領域を作り、リストを並べ替えられるようにします。果物を並べ替えたり、もう一方のリストに移したり、ゴミ箱に入れたりしてみてください：

<x-package of="dnd" />

## 追加する

```sh
cargo add egcpkg_dnd
```

## 構成

| 部品 | Rust | ECML |
| --- | --- | --- |
| ドラッグできるコンテンツ。payload を持つ | `draggable::Draggable` | `<Draggable>` |
| payload を受け取る領域 | `droppable::Droppable` | `<Droppable>` |
| 並べ替えや、ほかからの移動ができるリスト | `sortable::Sortable` | `<Sortable>` |
| そのリストの項目 | `sortable::SortableItem` | `<SortableItem>` |
| 項目のうち、ドラッグを始められる部分 | `draggable::handle` | `<DragHandle>` |

## 知っておくこと

- **知らせるのはドロップだけです。** 何がどこに落とされたかがわかり、データを動かすのはあなたのコードです。同じリスト内の移動には `move_within` が使えます。
- **グループで分けられます。** 領域が受け取るのは、型と `group` が同じ payload だけです。1 つのボードで列とカードの両方を並べ替えられます。
- **Escape でドラッグを取り消せます。** 項目は元の場所に戻ります。
- **リストがスクロールします。** スクロール領域の端の近くで項目を持っていると、リストがスクロールします。
- **これを土台にできます。** `drag` モジュールは並べ替えリスト自身が使っている部分で、[グリッドレイアウト](grid-layout.md)もこれで作られています。

## ECML から使う

payload は文字列です。ドロップすると、`Sortable` は payload を `dropped` に、位置を `index` に書き、`on_drop` を実行します：

<x-ecml of="dnd" />

すべてのオプションは [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_dnd) にあります。
