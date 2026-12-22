---
title: ネストしたリスト
description: 行が自分のリストを登録すると、リストの中にリストを作れます。
---

<x-ecml of="projects" />

## 使い方

リストはリフレクションなしでネストできます。行のフィールドにも `#[list]` を付けられます。行 `builder` の `.list` で子リストを登録することもできます。どちらの場合も、`e-for="task in project.tasks"` の `project.tasks` はその登録に解決されます。`project.name` が行バインディングに解決されるのと同じ仕組みです。

子リストの読み取り関数は親の行を受け取り、検索関数は変更可能な親の行の中を探すので、書き戻しは階層ごとに位置を特定します。

子の行の handler は親の行の型に書けます。`#[on("tasks.remove")]` の `self` はプロジェクトで、子の key を受け取ります。状態の側では `#[on("projects.tasks.remove")]` と書き、キーパス、ここでは (プロジェクト名, タスク `id`) を受け取ります。`.on` で登録した handler も同じです。

内側のループからも外側のエイリアスを使えますが、内側のエイリアスは外側と別の名前にする必要があります。最も外側のループ内での書き戻しは、そのループの終了時に反映され、重複キーは同じ親の行の中でだけ確認されます。

## Rust 側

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
