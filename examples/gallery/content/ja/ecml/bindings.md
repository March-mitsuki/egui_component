---
title: 状態のバインドとイベント処理
description: Rust が値、model、handler を登録し、テンプレートは登録されたものだけに触れます。
---

<x-ecml of="counter" />

## 使い方

`model` は読み書きできる値を公開します。getter は値を返し（フィールドを `clone` するか計算結果を返します）、setter は所有権のある値を受け取ります。「すべて完了」のような計算された `model` は、setter ですべての行を設定できます。

`bind` は読み取り専用の値や計算結果を公開します。`on` は状態を受け取る同期 handler を登録します。値の型は `String`、`bool`、`i32`、`i64`、アイコン（`icon::lucide::HEART` などの `egui::ImageSource`）に対応しています。

アイコンは `button` の `:icon_left` などで使います。`true` と `false` はリテラル用に予約されており、名前として登録できません。テンプレートは登録された名前にしかアクセスできず、計算はテンプレート式ではなく `bind` の getter に書きます。

`ecml::Bind` を derive すると、これらを状態のすぐ隣に書けます。フィールドには `#[model]` か `#[bind]` を、`#[ecml::bind]` ブロックのメソッドには `#[bind]`、`#[model(set = f)]`、`#[on]` を付けます。

`derived()` がそれぞれの名前で登録し、印のないものにはテンプレートから触れません。`builder` 自身の `model`、`bind`、`on` はクロージャを受け取り、両方を組み合わせて使えます。

編集は描画中に書き戻され、クリック handler は走査の後に実行されるため、その編集を読み取れます。ECML のデモはすべて下の状態を共有しているので、入力した名前はすべてのデモに表示されます。

## Rust 側

```rust
use egui_component::ecml;

#[derive(Default, ecml::Bind)]
struct State {
    // Readable and writable: e-model, interpolation, :disabled.
    #[model]
    name: String,
    // Read-only.
    #[bind]
    count: i32,
    #[model]
    enabled: bool,
}

#[ecml::bind]
impl State {
    // Calculations.
    #[bind]
    fn can_increment(&self) -> bool {
        self.enabled && self.count < 10
    }
    // Handlers for @click.
    #[on]
    fn increment(&mut self) {
        self.count += 1;
    }
    #[on]
    fn reset(&mut self) {
        self.count = 0;
    }
}

let view = ecml::View::<State>::builder()
    .derived()
    .load(ecml::source!("ui/counter.ecml"))?;
```
