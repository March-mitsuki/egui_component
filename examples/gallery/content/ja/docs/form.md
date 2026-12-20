---
title: Form
description: 入力しながら検証するフィールド。送信、リセット、スクリーンリーダーに読まれるエラー付き。
---

フォームは、どのフィールドに触れたか、送信を試みたかを記録し、すべてのフィールドが通ったときに知らせます。データはあなたの手元に置いたままです。フィールドを描く間だけ値を借ります。egui のウィジェットと同じです。

<x-demo of="Component::Form" />

## フィールド

`Form::show` はフォームの中身を描きます。`egui::Frame::show` と同じ使い方です。クロージャは `FormUi` を受け取り、`field` で各値をフォーム内で一意なキーとともに登録します。フィールドは builder で、`validate` が値を検証し、`show` がコントロールを描きます：

```rust
use egui_component::components::text_edit::TextEdit;
use egui_component::form::Form;

let result = Form::new("profile").show(ui, |form, ui| {
    form.field("name", &mut self.name)
        .validate(|name| {
            if name.trim().is_empty() {
                Err("Enter your name".into())
            } else {
                Ok(())
            }
        })
        .show(ui, |ui, name, invalid| {
            ui.add(TextEdit::singleline(name).invalid(invalid))
        });
});
```

`show` のクロージャは値と、そのフィールドがエラーを表示しているかを受け取るので、コントロールは無効の枠線を描けます。`validate` のないフィールドは常に通ります。あるフレームで描かれなかったフィールド（`if` の中など）は検証に加わりません。

## 送信とリセット

どのボタンからでも `form.request_submit()` を呼び、やり直すときは `form.request_reset()` を呼びます。1 行の入力欄で Enter を押しても送信されます。`Form::submit_on_enter(false)` で止められます。`show` はこのフレームで起きたことを返します：

```rust
if ui.add(Button::new("Save")).clicked() {
    form.request_submit();
}
// Form::show のあとで：
if result.submitted {
    save(&self.name);
}
if result.reset_requested {
    self.name.clear();
}
```

`submitted` はすべてのフィールドが通ったときだけ true です。リセットはフォーム自身の状態を消し、データはあなたがリセットします。フォームはデータを持たないからです。`changed`、`valid`、`errors` でこのフレームの詳細がわかります。

## エラー

フィールドはフォーカスを失ったあと、または送信を試みたあとにエラーを表示します。入力中に指摘されることはありません。メッセージはコントロールの下に、テーマの赤い小さな文字で出ます。`.error_ui(|ui, error| ..)` で描き方を変えられます。スクリーンリーダーはエラーをフィールドと一緒に読み上げます。Web の `aria-invalid` と `aria-describedby` と同じです。

## 外から送信する

ダイアログのフッターなど、フォームの中身の外にあるボタンからも、id で送信やリセットができます。フォームは次に描かれるときに処理します：

```rust
let id = Form::new("profile").id(ui);
// ...
Form::request_submit(ui.ctx(), id);
```

フォームは状態を egui のメモリーに置きます。自分で持つときは `.state(&mut self.form_state)` で `FormState` を渡し、その `request_submit` と `reset` を呼びます。

## 数値

`form::Number<T>` は数値を入力されたままの文字列で持つので、解析できない間はフィールドに「数値を入力してください」と出せます。`value()` が解析し、`raw_mut()` が編集する `String` です。

## ECML では

ECML の `<form>` と `<field validate="...">` は同じ仕組みの上にあります。[form タグ](../ecml/form.md)を参照してください。
