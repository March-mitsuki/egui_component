---
title: 可选值
description: 返回 None 的绑定会让可选属性保持未设置。
---

<x-ecml of="optional" />

## 用法

有些属性在 Rust 里本身就是可选的：`button` 的 `icon_left`、`icon_right` 和 `width`，`tooltip` 的 `text`，各控件的 `aria_label`，`text_edit` 的 `placeholder` 和 `width`，以及 `progress` 的 `value`。

这些属性写成 : 表达式时还可以用 `none`。`none` 是保留字，表示不设置这个属性，效果和没写一样，例如 `:icon_left="loading ? none : save_icon"`。常量写法 `aria_label="none"` 仍然是文字 "`none`"。

`.bind` 的 getter 可以返回任意值类型的 `Option`，`None` 同样表示不设置。可选属性接受 `Option` binding，普通的值按 `Some` 处理。

必填属性、文字插值和 `e-if` 等条件都不接受 `Option` binding：没有值时显示什么、算真还是假，在 Rust 的 getter 里决定。可写的 `Option<String>` `model` 只能用于 `select` 的 `e-model`。

## Rust 侧

```rust
// An Option binding: None leaves the attribute unset, like none in a template.
.bind("next_todo", |s| s.todos.iter().find(|t| !t.done).map(|t| t.title.clone()))
```
