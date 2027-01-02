---
title: Rust ウィジェット
description: 任意の egui コードを、props と slot を持つタグとして描画します。
---

<x-ecml of="widgets" />

## 使い方

Rust ウィジェットは、テンプレートがタグとして描画する egui のコードで、ECML にまだタグがない部品を補います。状態の `#[ecml::bind]` ブロックの関数に `#[widget]` を付けるか、`.widget("volume", |w| w.show(|ui, cx| ...))` でクロージャを登録し、テンプレートに `<x-volume />` と書きます。

行ウィジェットは `#[widget("todos.badge")]` と印を付け、ループ内で `<x-todo.badge>` と書きます。描画関数は `cx.row()` と `cx.key()` でその行を受け取ります。

描画関数はタグの位置の `Ui` に描画して `Response` を返し、`@click`、`@double_click`、`@secondary_click`、包んだ [tooltip](tooltip.md)、`View::response` はこれを使います。`disabled` はウィジェット全体を無効にします。

`cx.state()` は状態の読み取り専用です。変更は `cx.update(|s| ...)` でキューに入れ、走査の後にハンドラと一緒にフレームごとに 1 回実行されます。

`cx` の後の引数が、`max: f32` のようにウィジェットの `prop` になります。手書きでは `.prop::<f32>("max")` で宣言し、`cx.prop::<f32>("max")` で読みます。

`Option<T>` の `prop` は省略でき、`none` も書けます。`egui::Color32` の `prop` は `$theme` の色を受け付け、現在のテーマの色として読めます。

呼び出し側のデータを変えるには、引数を `#[model] value: i32` とし（手書きでは `.model::<i32>("value")`）、`cx.set("value", n)` で書き込みます。

または印に `handlers(on_change: fn())` を並べ（手書きでは `.handler::<fn()>("on_change")`）、`cx.call("on_change")` で実行します。

`Option<fn()>` は省略でき `none` も書けます。渡されたかどうかは `cx.has_handler(...)` でわかります。

テンプレートはコンポーネントの `&mut` や `fn()` の `prop` と同じく名前を渡します：`:value="count"` `:on_change="save"`。

`slot` は `#[widget(slots("default", "header"))]` か `.slots(["default", "header"])` で宣言し、`cx.slot("header", ui)` で描画し、埋められているかどうかは `cx.has_slot("header")` でわかります。

呼び出し側はコンポーネントの `slot` と同じように埋め、その内容は呼び出し側の名前と `id` を使います。

`<field validate="...">` のコントロールとして使うと、フィールドがエラーを表示している間 `cx.invalid()` が `true` になり、ウィジェットは無効の状態で描画できます。

`cx.id()` はタグの `id` で、フレーム間で変わらず行ごとに異なり、ウィジェットが保持する egui の状態に使います。タグ、`prop`、`slot` はテンプレートの読み込み時に検査されます。別の型で `prop` を読んだり、同じ `slot` を 2 回描いたりすると `panic` します。

## Rust 側

```rust
#[ecml::bind]
impl State {
    // A leaf widget: Rust draws an egui Slider and returns its Response.
    #[widget]
    fn volume(ui: &mut egui::Ui, cx: &mut ecml::Cx<State>) -> egui::Response {
        // State is read-only here; changes are queued with cx.update.
        let mut volume = cx.state().volume;
        let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false));
        if response.changed() {
            cx.update(move |s| s.volume = volume);
        }
        response
    }
    // A container: Rust draws the frame and places the template's slot content.
    // `title` is a prop.
    #[widget(slots("default"))]
    fn group(
        ui: &mut egui::Ui,
        cx: &mut ecml::Cx<State>,
        title: Option<String>,
    ) -> egui::Response {
        egui::Frame::group(ui.style())
            .show(ui, |ui| {
                if let Some(title) = title {
                    ui.strong(title);
                }
                cx.slot("default", ui);
            })
            .response
    }
    // A row widget: <x-todo.badge> inside e-for.
    #[widget("todos.badge")]
    fn badge(ui: &mut egui::Ui, cx: &mut ecml::RowCx<State, Todo, u32>) -> egui::Response {
        ui.label(&cx.row().title)
    }
}

// The same by hand, on the builder.
.widget("group", |w| {
    w.prop::<Option<String>>("title")
        .slots(["default"])
        .show(|ui, cx| {
            let title = cx.prop::<Option<String>>("title");
            // ...
        })
})
```
