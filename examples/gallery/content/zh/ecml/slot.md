---
title: slot
description: 组件放置传入内容的位置。
---

<x-ecml of="slot" />

## 用法

`slot` 标出组件在哪里绘制调用方写在它标签之间的内容。先在 `define Slots` 块里声明 `slot`，例如 `default` 和 `footer`，再用 `<slot />` 表示默认 `slot`，用 `<slot name="footer" />` 表示其他 `slot`。

调用方直接写在标签里的子元素填充 `default`，标签里直接写的 `<template #footer>` 填充 `footer`。这些内容属于调用方：它使用调用方的名字、循环别名和 `id`，看不到组件的 `props`。`<slot>` 的子元素是后备内容，在调用方没有填充时显示。

每个 `slot` 最多绘制一次，且不能位于组件的循环里；填充未声明的 `slot` 会报错。和 `template` 一样，`slot` 没有自己的区域；它接受 `name` 和 `visible`。

## 被导入的文件

```ecml
<!-- panel.ecml: drawn by <Panel>. The caller's content goes where each slot is. -->
define Props {
    title: String,
}
define Slots {
    default,
    footer,
}
<frame fill="$theme.colors.bg.subtle" stroke.width="1.0" stroke.color="$theme.colors.gray.l2"
       corner_radius="8" inner_margin="12">
    <layout item_spacing.y="8.0">
        <text font.weight="semi_bold">{{ title }}</text>
        <slot />
        <slot name="footer">
            <text size="xs" color="$theme.colors.fg.subtle">No footer given</text>
        </slot>
    </layout>
</frame>
```
