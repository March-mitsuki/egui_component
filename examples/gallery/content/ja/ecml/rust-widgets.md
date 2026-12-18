---
title: Rust ウィジェット
description: 任意の egui コードを、props と slot を持つタグとして描画します。
---

<x-ecml of="widgets" />

## 使い方

Rust ウィジェットは、テンプレートがタグとして描画する egui のコードで、ECML にまだタグがない部品を補います。`.widget("volume", |w| w.show(|ui, cx| ...))` で登録し、テンプレートに `<x-volume />` と書きます。

リストの行に登録した行ウィジェットはループ内で `<x-todo.badge>` と書き、描画関数は `cx.row()` と `cx.key()` でその行を受け取ります。

描画関数はタグの位置の `Ui` に描画して `Response` を返し、`@click`、`@double_click`、`@secondary_click`、包んだ [tooltip](tooltip.md)、`View::response` はこれを使います。`disabled` はウィジェット全体を無効にします。

`cx.state()` は状態の読み取り専用です。変更は `cx.update(|s| ...)` でキューに入れ、走査の後にハンドラと一緒にフレームごとに 1 回実行されます。`prop` は `.prop::<f32>("max")` で宣言し、`cx.prop::<f32>("max")` で読みます。

`Option<T>` の `prop` は省略でき、`none` も書けます。

呼び出し側のデータを変えるには、`.model::<i32>("value")` で宣言して `cx.set("value", n)` で書き込むか、`.handler::<fn()>("on_change")` で宣言して `cx.call("on_change")` で実行します。

`.handler::<Option<fn()>>(...)` は省略でき `none` も書けます。渡されたかどうかは `cx.has_handler(...)` でわかります。

テンプレートはコンポーネントの `&mut` や `fn()` の `prop` と同じく名前を渡します：`:value="count"` `:on_change="save"`。

`slot` は `.slots(["default", "header"])` で宣言し、`cx.slot("header", ui)` で描画し、埋められているかどうかは `cx.has_slot("header")` でわかります。

呼び出し側はコンポーネントの `slot` と同じように埋め、その内容は呼び出し側の名前と `id` を使います。

`<field validate="...">` のコントロールとして使うと、フィールドがエラーを表示している間 `cx.invalid()` が `true` になり、ウィジェットは無効の状態で描画できます。

`cx.id()` はタグの `id` で、フレーム間で変わらず行ごとに異なり、ウィジェットが保持する egui の状態に使います。タグ、`prop`、`slot` はテンプレートの読み込み時に検査されます。別の型で `prop` を読んだり、同じ `slot` を 2 回描いたりすると `panic` します。

## Rust 側

```rust
// A leaf widget: Rust draws an egui Slider and returns its Response.
.widget("volume", |w| {
    w.show(|ui, cx| {
        // State is read-only here; changes are queued with cx.update.
        let mut volume = cx.state().volume;
        let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false));
        if response.changed() {
            cx.update(move |s| s.volume = volume);
        }
        response
    })
})
// A container: Rust draws the frame and places the template's slot content.
.widget("group", |w| {
    w.prop::<Option<String>>("title")
        .slots(["default"])
        .show(|ui, cx| {
            egui::Frame::group(ui.style())
                .show(ui, |ui| {
                    if let Some(title) = cx.prop::<Option<String>>("title") {
                        ui.strong(title);
                    }
                    cx.slot("default", ui);
                })
                .response
        })
})
```
