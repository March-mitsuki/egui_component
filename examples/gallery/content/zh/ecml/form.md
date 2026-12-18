---
title: form
description: 一起校验、全部有效后才能提交的一组字段。
---

<x-ecml of="form" />

## 用法

`form` 使用 Rust 的 `form` 模块校验字段。

状态就是草稿：控件照常通过 `e-model` 写入状态，`<field validate="name">` 指定一个在 Rust 中用 `.validator(name, |state| ...)` 注册的校验函数，循环里用 `alias.name` 指定行的校验函数。

组件通过 `Validator` `prop` 接收校验函数，调用方写 `:rule="name"`，所以输入组件能参与调用方的表单。校验函数返回 `Err` 表示要显示的错误；它读取整个状态，所以可以比较两个字段。字段失去焦点后，或尝试提交之后，会显示错误，其中的 `text_edit` 或 `select` 也会标红。

表单里的 `@click="$submit"`（或任何处理器属性）会校验所有字段，全部通过后执行 `@submit`；在单行输入框里按 Enter 也会提交，除非 `submit_on_enter` 为 `false`。`$reset` 会清除提交尝试并执行 `@reset`，由 Rust 恢复草稿。

在表单外面，例如对话框的 `footer` 里，按钮用 `id` 指定表单：`$submit.<id>` 和 `$reset.<id>`。表单不能嵌套。

<x-attrs of="form" />
