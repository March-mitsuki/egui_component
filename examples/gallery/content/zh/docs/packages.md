---
title: 包
description: 用单独的 crate 添加更大的组件，Rust 和 ECML 都能用，也可以发布你自己的包。
---

包是给 egui_component 增加组件的 crate。主 crate 只放几乎每个应用都需要的部分；只有一部分应用需要的，比如拖放或聊天，做成包，这样你只编译用到的东西。

```rust
use egcpkg_grid_layout::{GridItem, GridLayout};

GridLayout::new(Id::unique("panels"), &mut state.layout).show(ui, |ui| {
    GridItem::new("cpu").show(ui, |ui| ui.add(Text::new("CPU")));
    GridItem::new("log").show(ui, |ui| ui.add(Text::new("Log")));
});
```

试试拖动面板，或者拉它的右下角：

<x-package of="grid_layout" />

## 为什么用它

- **就是普通的 crate。** 用 `cargo add` 安装，版本交给 Cargo 管理。
- **Rust 和 ECML 都能用。** 可以只用 Rust API，也可以在模板里把同样的组件写成标签。
- **可以互相组合。** 包可以和你自己的控件、其他包，以及其他 egui 库放在同一个窗口里。

本仓库有三个官方包：[拖放](../packages/drag-and-drop.md)、[网格布局](../packages/grid-layout.md)和[消息列表](../packages/message-scroll.md)。

<x-actions primary="查看介绍" primary_href="../packages/introduction.md" secondary="看混用示例" secondary_href="../packages/example.md" />
