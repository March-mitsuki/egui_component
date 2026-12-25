---
title: 拖放
description: 拖动内容、放到区域里，以及给列表排序。
---

`egcpkg_dnd` 让内容可以拖动，让区域可以接收，也可以给列表排序。试试给水果排序、移到另一个列表，或者扔进垃圾桶：

<x-package of="dnd" />

## 安装

```sh
cargo add egcpkg_dnd
```

## 组成部分

| 部分 | Rust | ECML |
| --- | --- | --- |
| 用户可以拖动的内容，带有 payload | `draggable::Draggable` | `<Draggable>` |
| 接收 payload 的区域 | `droppable::Droppable` | `<Droppable>` |
| 可以排序、也可以移入的列表 | `sortable::Sortable` | `<Sortable>` |
| 这种列表里的一项 | `sortable::SortableItem` | `<SortableItem>` |
| 一项里用来开始拖动的部分 | `draggable::handle` | `<DragHandle>` |

## 使用须知

- **只报告放下的结果。** 它告诉你放下了什么、该放到哪里，数据由你的代码移动。在同一个列表里移动时，可以用 `move_within`。
- **用分组区分。** 区域只接收类型和 `group` 都相同的 payload，所以一个看板可以同时给列和卡片排序。
- **按 Escape 取消拖动**，这一项会滑回原位。
- **列表会滚动。** 在滚动区域里，把一项拖到边缘附近，列表就会滚动。
- **可以在它上面继续构建。** `drag` 模块就是排序列表自己用的那部分，[网格布局](grid-layout.md)也是用它做的。

## 在 ECML 里使用

payload 是字符串。放下时，`Sortable` 把 payload 写进 `dropped`，把位置写进 `index`，然后运行 `on_drop`：

<x-ecml of="dnd" />

全部选项见 [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_dnd)。
