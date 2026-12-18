---
title: ネストしたリスト
description: 行が自分のリストを登録すると、リストの中にリストを作れます。
---

<x-ecml of="projects" />

## 使い方

リストはリフレクションなしでネストできます。行 `builder` の `.list` で子リストを登録すると、`e-for="task in project.tasks"` の `project.tasks` はその登録に解決されます。`project.name` が行バインディングに解決されるのと同じ仕組みです。

子リストの読み取り関数は親の行を受け取り、検索関数は変更可能な親の行の中を探すので、書き戻しは階層ごとに位置を特定します。子の行の handler はキーパス、ここでは (プロジェクト名, タスク `id`) を受け取ります。

内側のループからも外側のエイリアスを使えますが、内側のエイリアスは外側と別の名前にする必要があります。最も外側のループ内での書き戻しは、そのループの終了時に反映され、重複キーは同じ親の行の中でだけ確認されます。

## Rust 側

```rust
// A row registers a child list: read gets the parent row, find searches it.
.list("projects", |s| Box::new(s.projects.iter()),
      |s, name| s.projects.iter_mut().find(|p| p.name == *name), |p| p.name.clone(),
      |project| project
          .bind("name", |_, p| p.name.clone())
          .list("tasks",
                |_, p| Box::new(p.tasks.iter()),
                |p, id| p.tasks.iter_mut().find(|t| t.id == *id),
                |t| t.id,
                |task| task
                    .model("done", |t| t.done, |t, value| t.done = value)
                    // Handlers receive the key path (project name, task id).
                    .on("remove", |s, (name, id)| { /* ... */ })))
```
