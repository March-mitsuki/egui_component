---
title: 主题
description: 主题保存每个组件都会读取的颜色、圆角、字号和控件尺寸，分亮色和暗色两种模式。
---

## 一个文件，亮暗两种

`UiTheme` 包含两个 `Theme`：`light` 和 `dark`。它从 JSON 读取，通常是和应用放在一起的 `theme.json`：

```rust
use egui_component::theme::UiTheme;

// 嵌入到程序里，Web 上也能用。
let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json"))?;
// 或者在原生平台运行时从磁盘读取。
let ui_theme = UiTheme::from_json("assets/theme.json")?;

let theme = &ui_theme.light;
```

加载一次，保存在应用状态里。组件接收 `&Theme`，所以每一帧传入当前要绘制的那种模式。

## 主题里有什么

| 字段 | 含义 |
| --- | --- |
| `colors.bg` | 背景色：`base`、`subtle` 和 `accent` |
| `colors.fg` | 文字色：`base`、`subtle` 和 `accent` |
| `colors.primary` | 品牌色，是一个色阶 |
| `colors.gray`、`red`、`green`、`blue`、`yellow`、`orange` | 其他色阶 |
| `focus_ring` | 键盘焦点环的颜色和宽度 |
| `corner_radius` | 从 `xxs` 到 `xl` 的圆角大小 |
| `text_size` | 从 `xxs` 到 `xl` 的字号 |
| `button` | 每种按钮尺寸（`xs` 到 `lg`）的高度、内边距、字号和图标大小 |
| `avatar` | 每种头像尺寸的大小 |

一个色阶有十级，从 `l0`（亮色模式下最浅的色调）到 `l9`，另外还有 `foreground`，用于画在实色 `l5` 到 `l7` 上的文字。预设在每个色阶里使用相同的级别，所以 `red` 的组件和 `primary` 的同一个组件看起来一致：

```rust
let save = button::Style::new_solid_md(theme);
let delete = button::Style::new_solid_md_color(theme, theme.colors.red);
```

## 做自己的主题

最简单的方式是用[主题生成器](../theme-generator)：选主色、中性色调、圆角大小和焦点环，看一下预览，然后下载 `theme.json`。

也可以在代码里生成。`theme_gen::generate` 保留基础主题的尺寸，用一个种子颜色生成新的颜色、圆角和焦点环：

```rust
use egui_component::theme_gen;

let generated = theme_gen::generate(
    &ui_theme,
    theme_gen::Options {
        seed: egui::Color32::from_rgb(0x27, 0x74, 0xda),
        radius: 10.0,
        ..Default::default()
    },
);
```

## 检查对比度

`theme_gen::audit` 列出组件一起绘制、但没有达到所需 WCAG 对比度的颜色组合，比如背景上的文字，或填充色上的焦点环。列表为空说明全部通过。

```rust
for issue in theme_gen::audit(&ui_theme.dark) {
    println!("{} on {}: {:.1}:1, needs {}:1", issue.foreground, issue.background, issue.ratio, issue.required);
}
```

## 运行时修改

主题就是普通数据。克隆一份，改任何字段，再传进去，下一帧就用新的主题绘制。本站首页就是这样切换主色的。

```rust
let mut theme = ui_theme.light.clone();
theme.corner_radius.md = 12.0;
theme.colors.primary = ui_theme.light.colors.blue;
```
