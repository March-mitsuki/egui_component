---
title: 省略可能な値
description: None を返すバインディングは、省略可能な属性を未設定のままにします。
---

<x-ecml of="optional" />

## 使い方

Rust 側でも省略可能な属性があります。`button` の `icon_left`、`icon_right`、`width`、`tooltip` の `text`、各コントロールの `aria_label`、`text_edit` の `placeholder` と `width`、`progress` の `value` です。

これらを : 付きの式で書くときは `none` も使えます。`none` は予約語で、属性を書かなかったのと同じく未設定にします。例：`:icon_left="loading ? none : save_icon"`。定数の `aria_label="none"` は文字列 "`none`" のままです。

`.bind` の getter は任意の値型の `Option` を返せ、`None` も属性を未設定にします。省略可能な属性は `Option` バインディングを受け付け、通常の値は `Some` として扱われます。

必須の属性、テキストへの埋め込み、`e-if` などの条件は `Option` バインディングを受け付けません。値がないときに何を表示するか、真とみなすかどうかは Rust の getter で決めます。

書き込み可能な `Option<String>` モデルは `select` の `e-model` だけが受け付けます。

## Rust 側

```rust
// An Option binding: None leaves the attribute unset, like none in a template.
.bind("next_todo", |s| s.todos.iter().find(|t| !t.done).map(|t| t.title.clone()))
```
