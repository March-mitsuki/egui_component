---
title: 嵌套列表
description: 每一行也可以注册自己的列表，实现列表套列表。
---

<x-ecml of="projects" />

## 用法

列表可以嵌套，不需要反射。行的字段同样可以标注 `#[list]`，也可以在行 `builder` 上用 `.list` 注册子列表，`e-for="task in project.tasks"` 中的 `project.tasks` 会解析到这个注册项，就像 `project.name` 解析到行绑定一样。

子列表的读取函数拿到父行，查找函数在可变的父行里查找，所以写回会逐层定位。

子行的 handler 可以写在父行的类型上：`#[on("tasks.remove")]` 的 `self` 是项目，收到子行的 key。写在状态上则是 `#[on("projects.tasks.remove")]`，收到 key 路径，这里是 (项目名, 任务 `id`)，用 `.on` 注册的 handler 也一样。内层循环仍然可以使用外层别名，内层别名不能与外层重名。最外层循环内任何位置的写回都在它结束时才写入，重复 key 只在同一个父行内检查。

## Rust 侧

```rust
#[derive(ecml::Bind)]
struct State {
    #[list]
    projects: Vec<Project>,
}

#[derive(ecml::Bind)]
struct Project {
    #[key]
    #[bind]
    name: String,
    #[list]
    tasks: Vec<Todo>, // Todo has a #[key] id, as on the lists page
}

#[ecml::bind]
impl Project {
    #[bind]
    fn open(&self) -> i64 {
        self.tasks.iter().filter(|t| !t.done).count() as i64
    }
    // `task.remove` in the template: `self` is the project, `id` the task's key.
    #[on("tasks.remove")]
    fn remove(&mut self, id: &u32) {
        self.tasks.retain(|t| t.id != *id);
    }
}

ecml::View::<State>::builder().derived()
```
