---
title: 组件
description: 把模板拆成多个文件：定义 props，在使用的地方导入。
---

<x-ecml of="components" />

## 用法

一个文件可以把另一个文件当作标签来绘制。在根元素之前一行写一个 `import`，不加分号：`import TodoItem from "./todo_item.ecml"`。路径相对于写 `import` 的文件，以 `./` 或 `../` 开头。

名字由你决定，只要是合法的标签名且不和内置标签重名即可，用法是 `<TodoItem />`。这个标签绘制的是被引入文件唯一的根元素。每个文件都能看到 Rust 中注册的绑定、handler 和列表；循环别名和 `id` 则只在写它们的文件里有效。

组件用 `define Props` 块声明它接收的 `props`：花括号里的每一项写成 `name`: `Type`，后面可以跟 = 默认值，用逗号分隔，结尾逗号可写可不写。

类型必须显式写出，和 Rust 一样：`String`、`bool`、`i8`、`u8`、`i32`、`i64`、`u64`、`f32`、`icon`、`Color`（色阶，例如 `$theme.colors.red`，和 `button` 的 `color` 一样）、`Color32`（单个颜色，例如 `$theme.colors.gray.l7`）、`&mut T`（组件用 `e-model` 修改的值）、`fn()`（handler）、`Validator`（校验函数，写在 `<field validate="rule">` 上）、`Row<todos>`（列表中的一行）和 `List<todos>`（整个列表）。

`Option<T>`（`String`、数字、`icon`、`fn()` 或 `Validator`）可以不写或传 `none`，只能用在可选属性能用的地方：没有传的 `Option<fn()>` 用在 `@click` 上时不绑定 handler，没有传的 `Option<Validator>` 让字段不做校验。

Rust `enum` 也可以作为类型，按 Rust 的写法写成 `Status` 和 `Status::Published`：为它 `derive` `ecml::Enum`，并用 `.enum_type::<Status>()` 注册；`enum` 只能用 `==` 和 `!=` 比较，不能显示为文本。

没有根元素的文件是类型文件，里面写 `define type Name { ... }`，定义具名的一组 `props`；其他文件用 `import type { Name } from "./types.ecml"` 引入，用 `import type { Tone } from "egcpkg_badge"` 引入包的 `enum`，可以用 `as` 改名，并用 `define Props { ..Name, extra: bool }` 把类型展开到自己的 `props` 里。

默认值只能是字面量；没有默认值的 `prop` 必须传入。常量这样传：`title="Settings"`（也支持插值）；其他值用冒号，例如 `:done="todo.done"`、`:on_remove="todo.remove"` 或 `:todo="todo"`。

`prop` 是别名而不是副本：`&mut` `prop` 会写回调用方的 `model`，`fn()` `prop` 会调用调用方的 handler，`Row` `prop` 就是调用方的那一行。`prop` 会遮蔽同名的注册名。类型在调用方传入处和组件使用处都会严格检查。实例内部的 `id` 属于该实例，所以两个实例不会冲突。

在标签上写 `id` 后，`View::response` 用 "`item`" 读取实例的根元素，用 "`item.label`" 读取其中的元素。和 `TypeScript` 一样，`import` 关系可以成环，因为每个文件只读一次；但组件不能直接或间接地绘制它自己。

`ecml::source!` 在 release 和 WASM 构建中会把所有被引入的文件一起打包，原生 debug 构建中任何一个文件保存后都会重新加载。`inline` `source` 用 `Source::with_import` 添加它引入的文件。

## 被导入的文件

```ecml
<!-- todo_item.ecml: drawn by <TodoItem>. Props are typed, and aliases: todo is the
     caller's row, so e-model and todo.remove act on that row. -->
define Props {
    todo: Row<todos>,
    tint: Color = $theme.colors.red,
}
<layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
    <checkbox e-model="todo.done" aria_label="{{ todo.title }}" />
    <text :strikethrough="todo.done">{{ todo.title }}</text>
    <button size="xs" variant="ghost" :color="tint" @click="todo.remove">Delete</button>
</layout>
```
