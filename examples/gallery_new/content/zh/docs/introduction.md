---
title: 简介
description: 为 egui 打造的现代 UI 组件，自带主题和完整的样式系统，可以和你现有的控件放在一起用。
---

<x-demo of="Component::Button" />

## 这是什么

egui_component 是一套给 [egui](https://github.com/emilk/egui) 用的 UI 组件：按钮、输入框、菜单、对话框、日历等等。每个组件都是一个普通函数，像调用 egui 控件一样在 UI 代码里调用它，默认就是现代的样式。

## 设计原则

- **不侵入。** 库不会接管 egui 全局的 `Visuals`。组件可以和 egui 自带的控件放在一起，用在任何 `eframe` 应用或自己的 egui 集成里。
- **默认就好看。** 每个组件都有预设，比如 `button::Style::new_solid_md(theme)`，不做任何设置，第一个界面就是完整的样子。
- **每处都能改。** 样式就是一个普通的结构体。从预设开始，改任何字段：高度、内边距、颜色、圆角、字重。
- **亮色和暗色。** 一个主题同时包含两种颜色模式，给每个组件传你想要的那一种。

## 组件怎么调用

每个组件的形式都一样：`render(ui, ..., style, options)`。style 决定外观，options 决定行为，比如是否禁用、读屏软件怎么称呼它。

```rust
use egui_component::components::button;

if button::render(ui, "Save", button::Style::new_solid_md(theme), Default::default()).clicked() {
    save();
}
```

`theme` 是一个 `&Theme`，也就是应用主题的其中一种颜色模式。它从哪里来，见[主题](theming.md)。

## 包含什么

核心组件不需要额外依赖。少数部分是可选的 Cargo feature，只编译你用到的：

| Feature | 增加 |
| --- | --- |
| `calendar` | `calendar` 和 `date_picker` |
| `code` | 带语法高亮的 `code` 组件 |
| `lucide_icon` | 全套 Lucide 图标 |
| `markdown` | 按主题绘制的 Markdown 文档 |
| `ecml` | [ECML](../ecml/quick-start.md)，一种支持热重载的 egui 界面标记语言 |
| `full` | 以上全部 |

## 接下来

- [安装](installation.md)：添加依赖，选择 feature。
- [快速开始](quick-start.md)：一步步做出第一个窗口。
- [组件](../components/accordion.md)：每个组件的实时示例和代码。
