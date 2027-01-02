---
title: 構文ルール
description: どのテンプレートも従うルール：ルートは 1 つ、値は引用符付き、タグは閉じる。
---

## 使い方

テンプレートのルート要素は 1 つだけです。属性値は必ず引用符で囲み（値のない `e-else` と `bool` の省略形を除く）、要素は閉じタグか /> で閉じます。

コンポーネントのタグは `text_edit` のように Rust のモジュール名と同じで、`layout`、`template`、`slot` は組み込みの構造です。ルートより前に書けるのは、コメント、`import` の行、`define` のブロックだけです（[コンポーネント](components.md)を参照）。

ディレクティブは `e-`、動的属性はコロン、イベントは @ を使います。構造化された属性は `item_spacing.x` のようなドット区切りのパスで書きます。要素の内側にはコメントを書け、`amp`、`lt`、`gt`、`quot`、`apos` の 5 つの実体参照に対応しています。

未知のタグ、属性、名前や型の不一致はエラーになり、黙って無視されることはありません。テンプレートの上限は 256 `KiB`、64 階層です。`bool` 属性は値を書かずに名前だけでも書けます。`<button disabled>` は `disabled="true"` と同じです。

## 例

```ecml
<layout item_spacing.y="8.0">
    <!-- one root, quoted values, closed tags -->
    <text variant="heading">Title</text>
    <text_edit id="name" e-model="name" />
    <button :disabled="!can_save" @click="save">Save &amp; close</button>
</layout>
```
