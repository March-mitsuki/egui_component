---
title: Rust 控件
description: 把任意 egui 代码注册成标签，可以有自己的 props 和 slot。
---

<x-ecml of="widgets" />

## 用法

Rust 控件是由模板以标签形式绘制的 egui 代码，用来补上 ECML 还没有标签的组件。在状态的 `#[ecml::bind]` 块里用 `#[widget]` 标注一个函数，或者用 `.widget("volume", |w| w.show(|ui, cx| ...))` 注册闭包，然后在模板里写 `<x-volume />`。

行控件标注 `#[widget("todos.badge")]`，在循环里写成 `<x-todo.badge>`，绘制函数可以用 `cx.row()` 和 `cx.key()` 拿到这一行。

绘制函数在标签所在位置的 `Ui` 里绘制并返回 `Response`，`@click`、`@double_click`、`@secondary_click`、包裹它的 [tooltip](tooltip.md) 和 `View::response` 都使用它；`disabled` 会禁用整个控件。

`cx.state()` 只能读取状态，修改要用 `cx.update(|s| ...)` 排队，它和 handler 一起在遍历结束后执行，每帧一次。

`cx` 之后的参数就是控件的 `prop`，例如 `max: f32`；`Option<T>` 类型的 `prop` 可以不写，也可以写 `none`。`egui::Color32` 类型的 `prop` 接受 `$theme` 颜色，读到的是当前主题下的颜色。手写时用 `.prop::<f32>("max")` 声明，用 `cx.prop::<f32>("max")` 读取。

要修改调用方的数据，把参数标注为 `#[model] value: i32`（手写用 `.model::<i32>("value")`），再用 `cx.set("value", n)` 写入。

也可以在标注里列出 `handlers(on_change: fn())`（手写用 `.handler::<fn()>("on_change")`），再用 `cx.call("on_change")` 运行；`Option<fn()>` 可以不写或写 `none`，用 `cx.has_handler(...)` 判断有没有传。

模板和组件的 `&mut`、`fn()` `prop` 一样传名字：`:value="count"` `:on_change="save"`。

用 `#[widget(slots("default", "header"))]` 或 `.slots(["default", "header"])` 声明 `slot`，用 `cx.slot("header", ui)` 绘制，用 `cx.has_slot("header")` 判断有没有填写：调用方像填组件的 `slot` 一样填写，内容沿用调用方的名字和 `id`。

作为 `<field validate="...">` 的控件时，字段显示错误期间 `cx.invalid()` 为 `true`，控件可以据此画出无效状态。`cx.id()` 是这个标签的 `id`，跨帧不变、每行各不相同，用于控件自己保存的 egui 状态。

标签、`prop` 和 `slot` 在加载模板时检查；用别的类型读取 `prop`，或者把一个 `slot` 画两次，会直接 `panic`。

## Rust 侧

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
