---
title: Nested lists
description: A row can register a list of its own, for lists inside lists.
---

<x-ecml of="projects" />

## Usage

Lists can nest without reflection. A row's own field can be marked `#[list]`, or registered with `.list` on its row builder, and `e-for="task in project.tasks"` resolves `project.tasks` to that registration, just as `project.name` resolves to a row binding. The child read accessor receives the parent row, and its lookup searches the mutable parent row, so writes are located level by level.

A handler of a child row can go on the parent row's type, `#[on("tasks.remove")]` with `self` as the project, and receives the child's key. On the state, `#[on("projects.tasks.remove")]` receives the key path, here (project name, task `id`), as handlers registered with `.on` do. Inner loops can still use outer aliases, and an inner alias must differ from outer ones. Writes anywhere inside the outermost loop are applied when it finishes, and duplicate keys are checked within one parent row.

## In Rust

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
