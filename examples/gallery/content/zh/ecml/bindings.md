---
title: 绑定状态与处理事件
description: Rust 注册值、model 和 handler；模板只能访问已注册的内容。
---

<x-ecml of="counter" />

## 用法

`model` 暴露可读写的值：getter 返回值（`clone` 字段或返回计算结果），setter 接收拥有所有权的值。像"全部完成"这样的计算 `model` 可以在 setter 里设置每一行。`bind` 暴露只读值或计算结果。`on` 注册接收状态的同步 handler。

支持的值类型为 `String`、`bool`、`i32`、`i64` 和图标（`egui::ImageSource`，例如 `icon::lucide::HEART`），图标供 `button` 的 `:icon_left` 等属性使用。`true` 和 `false` 保留为字面量，不能注册为名称。

派生 `ecml::Bind`，就能把这些写在状态旁边：字段标注 `#[model]` 或 `#[bind]`，`#[ecml::bind]` 块里的方法标注 `#[bind]`、`#[model(set = f)]` 或 `#[on]`。`derived()` 用它们自己的名字注册，没有标注的模板访问不到。`builder` 自己的 `model`、`bind` 和 `on` 则接收闭包，两种写法可以混用。

模板只能访问已注册的名称，计算应放在 `bind` 的 getter 中，而不是写在模板表达式里。编辑在绘制时立即写回；点击 handler 在遍历结束后执行，能读到这些编辑。所有 ECML demo 共用下面的状态，所以你输入的名字会出现在每个 demo 中。

## Rust 侧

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
