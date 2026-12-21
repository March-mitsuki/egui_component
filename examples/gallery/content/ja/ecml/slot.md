---
title: slot
description: コンポーネントが受け取った内容を置く場所。
---

<x-ecml of="slot" />

## 使い方

`slot` は、呼び出し側がタグの間に書いた内容をコンポーネントのどこに描画するかを示します。

`define Slots` のブロックで `default` や `footer` のように `slot` を宣言し、既定の `slot` には `<slot />`、それ以外には `<slot name="footer" />` と書きます。

呼び出し側がタグの中に直接書いた子要素は `default` を埋め、タグの直下の `<template #footer>` は `footer` を埋めます。内容は呼び出し側のもので、呼び出し側の名前、ループのエイリアス、`id` を使い、コンポーネントの `props` は見えません。

`<slot>` の子要素は代わりの内容で、呼び出し側が何も渡さないときに描画されます。各 `slot` は 1 回まで、コンポーネントのループの外でだけ描画でき、宣言していない `slot` を埋めるとエラーになります。

`template` と同じく `slot` は自分の領域を持たず、`name` と `visible` を受け付けます。

## インポートされるファイル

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
