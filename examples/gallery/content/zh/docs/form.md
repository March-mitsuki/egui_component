---
title: Form
description: 边输入边校验的字段，带提交、重置，以及会被读屏器读出的错误信息。
---

表单记录哪些字段被碰过、是否尝试过提交，并在所有字段都通过时告诉你。数据仍然放在你自己那里：字段绘制时表单借用它的值，和任何 egui 组件一样。

<x-demo of="Component::Form" />

## 字段

`Form::show` 绘制表单内容，用法和 `egui::Frame::show` 一样。它的闭包拿到一个 `FormUi`，用 `field` 以表单内唯一的 key 登记每个值。字段是一个 builder：`validate` 检查值，`show` 绘制控件：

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

`show` 的闭包拿到值，以及这个字段是否显示错误，控件可以据此画出无效边框。没有 `validate` 的字段总是通过。某一帧没有绘制的字段（比如在 `if` 后面）不参与校验。

## 提交和重置

在任意按钮里调用 `form.request_submit()`，要重来就调用 `form.request_reset()`。在单行输入框里按 Enter 也会提交，除非用 `Form::submit_on_enter(false)` 关掉。`show` 返回这一帧发生了什么：

```rust
if ui.add(Button::new("Save")).clicked() {
    form.request_submit();
}
// Form::show 之后：
if result.submitted {
    save(&self.name);
}
if result.reset_requested {
    self.name.clear();
}
```

只有所有字段都通过时 `submitted` 才为 true。重置会清空表单自己的状态，数据由你来重置，因为表单从不持有它。`changed`、`valid` 和 `errors` 提供这一帧的更多信息。

## 错误

字段失去焦点后，或尝试提交后，才显示错误，避免用户还在输入时就被提示。错误信息是控件下方主题红色的小字；`.error_ui(|ui, error| ..)` 可以按你的方式绘制。读屏器会和字段一起读出错误，就像网页上的 `aria-invalid` 和 `aria-describedby`。

## 从外部提交

表单内容之外的按钮，比如对话框底部的按钮，可以按 id 提交或重置表单；表单下次绘制时处理这个请求：

```rust
let id = Form::new("profile").id(ui);
// ...
Form::request_submit(ui.ctx(), id);
```

表单把状态存在 egui 的内存里。要自己保存，用 `.state(&mut self.form_state)` 传入一个 `FormState`，并在它上面调用 `request_submit` 和 `reset`。

## 数字

`form::Number<T>` 把数字保存为用户输入的文字，所以文字解析不了时，字段可以显示"请输入数字"。`value()` 负责解析，`raw_mut()` 是要编辑的 `String`。

## 在 ECML 中

ECML 的 `<form>` 和 `<field validate="...">` 建立在同一套系统上；见 [form 标签](../ecml/form.md)。
