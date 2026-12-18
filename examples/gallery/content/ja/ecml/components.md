---
title: コンポーネント
description: テンプレートをファイルに分割します。props を定義し、使う場所でインポートします。
---

<x-ecml of="components" />

## 使い方

ファイルは別のファイルをタグとして描画できます。ルート要素より前に、1 行に 1 つずつセミコロンなしで `import` を書きます：`import TodoItem from "./todo_item.ecml"`。パスは `import` を書いたファイルからの相対パスで、`./` か `../` で始めます。

名前は自由に決められ、組み込みでない有効なタグ名なら何でもよく、`<TodoItem />` のように使います。タグは読み込んだファイルの唯一のルートを描画します。

どのファイルからも Rust で登録したバインディング、ハンドラ、リストが見えますが、ループのエイリアスと `id` はそれを書いたファイルの中だけで有効です。コンポーネントは `define Props` のブロックで受け取るものを宣言します。

波かっこの中の各項目は `name`: `Type` と書き、必要なら = 既定値を続け、カンマで区切ります。末尾のカンマは書いても書かなくてもかまいません。

型は Rust と同じく明示します：`String`、`bool`、`i8`、`u8`、`i32`、`i64`、`u64`、`f32`、`icon`、`Color`（`button` の `color` と同じく `$theme.colors.red` のようなスケール）、`Color32`（`$theme.colors.gray.l7` のような 1 色）、`&mut T`（コンポーネントが `e-model` で編集する値）、`fn()`（ハンドラ）、`Validator`（`<field validate="rule">` に書く検証関数）、`Row<todos>`（リストの 1 行）、`List<todos>`（リスト全体）。

`Option<T>`（`String`、数値、`icon`、`fn()`、`Validator`）は省略するか `none` を渡せ、省略可能な属性と同じ場所でだけ使えます。

渡されなかった `Option<fn()>` を `@click` に書くとハンドラはなく、渡されなかった `Option<Validator>` ではフィールドを検証しません。Rust の `enum` も型として使え、Rust と同じく `Status`、`Status::Published` と書きます。

`ecml::Enum` を `derive` し、`.enum_type::<Status>()` で登録します。`enum` は `==` と `!=` でだけ比較でき、テキストとしては表示できません。

ルート要素のないファイルは型ファイルで、`define type Name { ... }` で名前付きの `props` の組を定義します。

ほかのファイルは `import type { Name } from "./types.ecml"` で取り込み、パッケージの `enum` は `import type { Tone } from "egcpkg_badge"` で取り込みます。

`as` で名前を変えられ、`define Props { ..Name, extra: bool }` で型を自分の `props` に展開できます。既定値はリテラルで、既定値のない `prop` は必ず渡します。

定数は `title="Settings"` のように（補間も使えます）、それ以外はコロンを付けて `:done="todo.done"`、`:on_remove="todo.remove"`、`:todo="todo"` のように渡します。`prop` はコピーではなく別名です。

`&mut` `prop` は呼び出し側の `model` に書き戻し、`fn()` `prop` は呼び出し側のハンドラを実行し、`Row` `prop` は呼び出し側の行そのものです。`prop` は同じ名前の登録名を隠します。型は、呼び出し側が渡す箇所とコンポーネントが使う箇所の両方で厳密に検査されます。

インスタンス内の `id` はそのインスタンスのものなので、2 つのインスタンスが衝突することはありません。タグに `id` を付けると、`View::response` でインスタンスのルートを "`item`"、その中の要素を "`item.label`" として読めます。

各ファイルは一度しか読まれないため、`TypeScript` と同じく `import` は循環してもかまいませんが、コンポーネントが直接または間接に自分自身を描画することはできません。

`ecml::source!` は release と WASM のビルドで読み込むファイルをすべて埋め込み、ネイティブの debug ビルドではどのファイルを保存しても再読み込みします。`inline` のソースは、読み込むファイルを `Source::with_import` で追加します。

## インポートされるファイル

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
