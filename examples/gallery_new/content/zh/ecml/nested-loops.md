---
title: 嵌套列表
description: 每一行也可以注册自己的列表，实现列表套列表。
---

<x-ecml of="projects" />

## 用法

列表可以嵌套，不需要反射。行 `builder` 用 `.list` 注册子列表，`e-for="task in project.tasks"` 中的 `project.tasks` 会解析到这个注册项，就像 `project.name` 解析到行绑定一样。

子列表的读取函数拿到父行，查找函数在可变的父行里查找，所以写回会逐层定位。子行的 handler 收到 key 路径，这里是 (项目名, 任务 `id`)。内层循环仍然可以使用外层别名，内层别名不能与外层重名。最外层循环内任何位置的写回都在它结束时才写入，重复 key 只在同一个父行内检查。

## Rust 侧

```rust
rs
```
