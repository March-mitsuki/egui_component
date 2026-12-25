---
title: e-for でリストを描画
description: Rust が登録したリストの行ごとに要素を繰り返します。
---

<x-ecml of="todos" />

## 使い方

`e-for="todo in todos"` は、Rust が登録したリストの行ごとに要素を繰り返します。ルート要素以外のどの要素にも使えます。フィールドに `#[list]` を、行を識別するフィールドに `#[key]` を付けます。`filter` は表示する行を選びます。

行の型に印を付けたメソッドは、その行自身に作用します。行の削除のようにそれ以上を変える handler は、状態の側に `#[on("todos.remove")]` として書き、行の key を受け取ります。

並べ替えたい場合や、行が複数のフィールドから来る場合は、イテレータを返すメソッドに印を付け、書き戻す行の探し方を `#[list(find = Self::find_todo)]` で示します。`builder` の `.list` は同じ内容をクロージャで受け取ります。

行は位置ではなく Rust が返す key で識別されるため、行の追加・削除・並べ替えをしても、フォーカスと編集状態は行についていきます。ループ内の `todo.name` はその行の登録項目にだけアクセスでき、行イベントは `@click="todo.remove"` と書きます。

handler はその行の key を受け取ります。ループ内の `model` の編集はループの終了時に書き戻されるため、同じ行の後ろにあるコントロールには次の pass で新しい値が表示されます。同じ key の行は最初の 1 行だけが表示され、重複は報告されます。リストはネストもできます。

[ネストしたリスト](nested-loops.md)を参照してください。`e-for` の要素に明示的な `id` を付けると、テンプレートを編集しても行内のフォーカスが保たれます。

## Rust 側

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
