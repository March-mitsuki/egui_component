---
title: 用 e-for 渲染列表
description: 按 Rust 注册的列表逐行重复一个元素。
---

<x-ecml of="todos" />

## 用法

`e-for="todo in todos"` 会按 Rust 注册的列表逐行重复所在元素，可以用在除根元素以外的任何元素上。用 `#[list]` 标注字段，用 `#[key]` 标注行里用来识别它的字段；`filter` 选出要显示的行。

标注在行类型上的方法作用于这一行本身；要改动更多内容的 handler（例如删除这一行）写在状态上，标注 `#[on("todos.remove")]`，会收到这一行的 key。

需要排序，或者行来自多个字段时，改为标注一个返回迭代器的方法，并说明如何找到要写回的行：`#[list(find = Self::find_todo)]`。`builder` 的 `.list` 以闭包接收同样的内容。每一行由 key 标识，而不是按位置，因此增删或重排行时，焦点和编辑状态会跟着行走。

循环内的 `todo.name` 只能访问该行自己的注册项，行事件写作 `@click="todo.remove"`，handler 会收到这一行的 key。循环内的 `model` 编辑在循环结束时才写回，所以同一行里后面的控件要到下一个 pass 才显示新值。相同 key 只显示第一行，重复的会被报告。

列表也可以嵌套，见[嵌套列表](nested-loops.md)。给 `e-for` 元素加上显式 `id`，这样修改模板后行内的焦点也能保留。

## Rust 侧

```rust
#[derive(ecml::Bind)]
struct State {
    #[list(filter = Self::shows)]
    todos: Vec<Todo>,
    #[model]
    hide_done: bool,
}

#[ecml::bind]
impl State {
    // Rust decides which rows to show.
    fn shows(&self, todo: &Todo) -> bool {
        !(self.hide_done && todo.done)
    }
    // `todo.remove` in the template; it receives the row's key.
    #[on("todos.remove")]
    fn remove(&mut self, id: &u32) {
        self.todos.retain(|t| t.id != *id);
    }
}

#[derive(ecml::Bind)]
struct Todo {
    #[key]
    id: u32,
    #[model]
    title: String,
    #[model]
    done: bool,
}

ecml::View::<State>::derived()

// The same list by hand: the rows to show, a lookup by key, the key, and the row.
ecml::View::<State>::builder().list(
    "todos",
    |s| Box::new(s.todos.iter().filter(move |t| s.shows(t))),
    |s, id| s.todos.iter_mut().find(|t| t.id == *id),
    |t| t.id,
    |row| {
        row.model("done", |t| t.done, |t, value| t.done = value)
            .model("title", |t| t.title.clone(), |t, value| t.title = value)
            .on("remove", |s, id| s.todos.retain(|t| t.id != *id))
    },
)
```
