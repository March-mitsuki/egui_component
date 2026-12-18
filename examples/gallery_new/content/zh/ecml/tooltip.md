---
title: tooltip
description: 包裹的元素被悬停或获得键盘焦点时显示的一小段文字。
---

<x-ecml of="tooltip" />

## 用法

`tooltip` 正好包裹一个元素，并在原位置绘制它。这个元素被鼠标悬停或获得键盘焦点时，Rust `tooltip` 组件会在旁边显示 `text`；按 `Esc` 隐藏，直到鼠标移开、焦点离开。被包裹的元素保留自己的 id、事件和读屏名称，所以 `@click` 和 `View::response` 照常可用。

任何元素都可以包裹：按钮、图标按钮、徽章、文字，或 Rust 控件（`x-` 标签）。Rust 的 tooltip 附着在元素的 response 上，自身不占位置，所以它只包一个元素，不能包一组。`template`、`slot`、`dialog` 和 `drawer` 自身不占位置，不能被包裹。`e-if` 和 `e-for` 写在 `<tooltip>` 上，不写在里面的元素上。

`text` 支持插值。`:text` 接受表达式，值为 `none`（或值为 `None` 的 `Option` 绑定）时元素没有提示，例如上面的开关。

## 样式字段

提示的外观交给主题设置，这个标签不接受样式字段。
