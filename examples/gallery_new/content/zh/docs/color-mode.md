---
title: 颜色模式
description: 每一帧选择亮色或暗色主题，跟随系统设置，并让 egui 自带的控件保持一致。
---

## 每帧选一种模式

主题文件包含两种模式。在状态里保存一个标志，把对应的 `Theme` 传给组件：

```rust
let theme = if self.dark { &self.ui_theme.dark } else { &self.ui_theme.light };
button::render(ui, "Save", button::Style::new_solid_md(theme), Default::default());
```

其他什么都不用改：下一帧所有组件都会用另一种模式绘制。

## 跟随系统

egui 知道系统的颜色模式，在浏览器里它读取 `prefers-color-scheme`。在应用启动时读取一次，之后用按钮切换：

```rust
if !self.mode_picked {
    self.mode_picked = true;
    self.dark = ui.ctx().system_theme() == Some(egui::Theme::Dark);
}
```

## 让 egui 的控件保持一致

egui_component 从不修改 egui 的 `Visuals`，所以 egui 自带的控件和面板保持原样。请自己设置 egui 的模式，并把主题的背景色给面板：

```rust
let mut visuals = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
visuals.panel_fill = theme.colors.bg.base;
ui.ctx().set_visuals(visuals);
```

## 顶栏里的切换按钮

本站顶部的太阳和月亮按钮就是一个 `icon_button`：

```rust
let icon = if self.dark { lucide::SUN } else { lucide::MOON };
if icon_button::render(ui, icon, "Toggle dark mode", icon_button::Style::new_ghost_md(theme)).clicked() {
    self.dark = !self.dark;
}
```
