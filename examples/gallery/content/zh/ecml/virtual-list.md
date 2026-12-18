---
title: virtual_list
description: 只绘制可见的行，适合成千上万行的列表。
---

<x-ecml of="virtual_list" />

## 用法

`virtual_list` 只绘制外层滚动区域视口附近的行，对应 Rust 的 `virtual_list` 组件。把 `e-for` 循环放在它里面，可以直接放，也可以经过 `template`、`slot` 或 `e-if`；放在其他元素里的循环（比如循环外面包了一层 `layout`）会全部绘制。

行按 key 区分，绘制时测量高度，测量前按已测量行的平均值估算，所以行高可以各不相同。`overscan` 是 `f32`（默认 `120.0`），表示视口上下各多绘制多远；`estimated_height` 是 `f32`（默认 `24.0`），表示还没有任何行被测量时一行的高度。

`anchor`（默认 `true`）在视口上方的行高度变化时（比如在顶部插入行）保持视口内容不动，需要配合本库的 `scroll_area`。持有键盘焦点的行即使在视口外也会绘制。行从上往下排列，目前只支持纵向。

<x-attrs of="virtual_list" />
