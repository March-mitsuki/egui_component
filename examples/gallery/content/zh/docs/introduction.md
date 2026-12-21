---
title: 简介
description: 为 egui 打造的现代 UI 组件，自带主题和完整的样式系统，可以和你现有的控件放在一起用。
---

<x-demo of="Component::Button" />

## 这是什么

egui_component 是一套给 [egui](https://github.com/emilk/egui) 用的 UI 组件：按钮、输入框、菜单、对话框、日历等等。每个组件都是一个 egui 控件，像 egui 自带的控件一样在 UI 代码里添加它，默认就是现代的样式。

## 设计原则

- **不侵入。** 库不会接管 egui 全局的 `Visuals`。组件可以和 egui 自带的控件放在一起，用在任何 `eframe` 应用或自己的 egui 集成里。
- **默认就好看。** 每个组件的外观都来自主题，不做任何设置，第一个界面就是完整的样子。
- **每处都能改。** 样式就是一个普通的结构体。从 `ButtonStyle::builder().build(ui)` 开始，改任何字段：高度、边距、颜色、圆角、字重。
- **亮色和暗色。** 一个主题同时包含两种颜色模式，组件按 egui 的 visuals 当前所在的那一种绘制。

## 组件怎么调用

组件和 egui 自带的控件一样是 builder：用 `new` 创建，用它的方法设置不同的地方，再用 `ui.add` 添加，返回 egui 的 `Response`。包含其他内容的组件，比如卡片或对话框，最后改用 `show` 和一个闭包。

```rust
use egui_component::components::button::Button;

if ui.add(Button::new("Save")).clicked() {
    save();
}
```

颜色和尺寸来自应用用 `egui_component::set_theme` 设置一次的主题。主题里有什么，见[主题](theming.md)；只改一个组件的外观，见[组件样式](styling.md)。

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
