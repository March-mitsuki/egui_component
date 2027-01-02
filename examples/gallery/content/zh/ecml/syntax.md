---
title: 语法规则
description: 每个模板都遵守的规则：一个根元素、值加引号、标签闭合。
---

## 用法

模板必须且只能有一个根元素。属性值必须带引号（不带值的 `e-else` 和 `bool` 简写除外），元素用闭合标签或 /> 结束。组件标签与 Rust 模块名一致，例如 `text_edit`；`layout`、`template` 和 `slot` 是内置结构。

根元素之前只能写注释、`import` 行和 `define` 块（见[组件](components.md)）。指令使用 `e-`，动态属性使用冒号，事件使用 @。结构化属性使用点号路径，例如 `item_spacing.x`。元素内部可以写注释，支持 `amp`、`lt`、`gt`、`quot`、`apos` 五种实体。

未知标签、属性、名称以及类型不匹配都会报错，不会被静默忽略。模板上限为 256 `KiB`、64 层。没有值的 `bool` 属性也可以只写名字，例如 `<button disabled>` 等于 `disabled="true"`。

## 示例

```ecml
<layout item_spacing.y="8.0">
    <!-- one root, quoted values, closed tags -->
    <text variant="heading">Title</text>
    <text_edit id="name" e-model="name" />
    <button :disabled="!can_save" @click="save">Save &amp; close</button>
</layout>
```
