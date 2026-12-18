---
title: 颜色模式
description: 用 egui 自己的颜色模式在亮色和暗色主题之间切换，跟随系统设置，并让 egui 的面板使用主题的背景色。
---

## egui 的模式就是主题的模式

一个主题文件同时包含两种模式，组件按 egui 的 visuals 当前所在的那一种绘制。像切换 egui 自带控件一样切换它：

```rust
ui.ctx().set_theme(egui::Theme::Dark);
```

不需要改别的：下一帧所有组件都会用另一种模式绘制。在组件内部，`ui.visuals().dark_mode` 说明当前绘制的是哪一种。

## 跟随系统

egui 默认跟随系统的模式，在浏览器里读取 `prefers-color-scheme`。切换之后想回到跟随系统：

```rust
ui.ctx().set_theme(egui::ThemePreference::System);
```

## 让面板使用主题的背景色

egui_component 从不修改 egui 的 `Visuals`，所以 egui 自带的控件和面板保持原样。想让面板使用主题的背景色，就在应用启动时为每种模式设置一次 egui 的 visuals：

```rust
for (mode, theme) in [(egui::Theme::Light, &ui_theme.light), (egui::Theme::Dark, &ui_theme.dark)] {
    let mut visuals = mode.default_visuals();
    visuals.panel_fill = theme.colors.bg.base;
    cc.egui_ctx.set_visuals_of(mode, visuals);
}
```

## 页头的切换按钮

本站顶部的太阳和月亮按钮是一个 `IconButton`：

```rust
let dark = ui.visuals().dark_mode;
let icon = if dark { lucide::SUN } else { lucide::MOON };
let ghost = IconButtonStyle::from_theme(ui, ButtonVariant::Ghost, None, ButtonSize::Md);
if ui.add(IconButton::new(icon, "Toggle dark mode").style(ghost)).clicked() {
    ui.ctx().set_theme(if dark { egui::Theme::Light } else { egui::Theme::Dark });
}
```
