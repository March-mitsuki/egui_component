---
title: 网格布局
description: 用户可以移动和调整大小的面板网格。
---

`egcpkg_grid_layout` 把宽度分成若干列，每个面板占其中几格。用户可以移动面板、调整大小，其他面板会让出位置。用起来和 react-grid-layout 类似。

<x-package of="grid_layout" />

## 安装

```sh
cargo add egcpkg_grid_layout
```

## 组成部分

| 部分 | Rust | ECML |
| --- | --- | --- |
| 网格 | `GridLayout` | `<GridLayout>` |
| 一个面板，用 key 标识 | `GridItem` | `<GridItem>` |
| 面板里用来开始拖动的部分 | `handle` | `<GridHandle>` |
| 每个面板的位置 | `Layout` | `String` 里的 JSON |

## 使用须知

- **布局由你保存。** 用 `layout.to_json()` 和 `Layout::from_json` 与文本互相转换。只有用户松手时布局才会改变，`changed` 会告诉你。
- **列数随时可以改**，比如跟着窗口宽度变。放不下的面板会堆叠起来，空间够了再回到原位。
- **面板会往上填补空位。** 用 `Compact::None` 可以让它们留在原地。
- **面板可以有限制。** 设置 `min_size` 和 `max_size`，或者禁止某个面板移动或调整大小。
- **面板自己不画边框。** 里面放 `Card` 或任何东西都可以。

## 在 ECML 里使用

`layout` 是一个字符串。一开始为空时，面板会依次排列：

<x-ecml of="grid_layout" />

全部选项见 [README](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_grid_layout)。
