---
title: 绑定状态与处理事件
description: Rust 注册值、model 和 handler；模板只能访问已注册的内容。
---

<x-ecml of="counter" />

## 用法

`model` 暴露可读写的值：getter 返回值（`clone` 字段或返回计算结果），setter 接收拥有所有权的值。像"全部完成"这样的计算 `model` 可以在 setter 里设置每一行。`bind` 暴露只读值或计算结果。`on` 注册接收状态的同步 handler。

支持的值类型为 `String`、`bool`、`i32`、`i64` 和图标（`egui::ImageSource`，例如 `icon::lucide::HEART`），图标供 `button` 的 `:icon_left` 等属性使用。`true` 和 `false` 保留为字面量，不能注册为名称。

模板只能访问已注册的名称，计算应放在 `bind` 的 getter 中，而不是写在模板表达式里。编辑在绘制时立即写回；点击 handler 在遍历结束后执行，能读到这些编辑。所有 ECML demo 共用下面的状态，所以你输入的名字会出现在每个 demo 中。

## Rust 侧

```rust
use egui_component::ecml;

#[derive(Default)]
struct State {
    name: String,
    count: i32,
    enabled: bool,
}

let view = ecml::View::<State>::builder()
    // Readable and writable: e-model, interpolation, :disabled.
    .model("name", |s| s.name.clone(), |s, value| s.name = value)
    .model("enabled", |s| s.enabled, |s, value| s.enabled = value)
    // Read-only values and calculations.
    .bind("count", |s| s.count)
    .bind("can_increment", |s| s.enabled && s.count < 10)
    // Handlers for @click.
    .on("increment", |s| s.count += 1)
    .on("reset", |s| s.count = 0)
    .load(ecml::source!("ui/counter.ecml"))?;
```
