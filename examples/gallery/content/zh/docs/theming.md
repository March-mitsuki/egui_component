---
title: 主题
description: 主题保存每个组件都会读取的颜色、圆角、阴影、字号和控件尺寸，分亮色和暗色两种模式。
---

## 一个文件，亮暗两种

`UiTheme` 包含两个 `Theme`：`light` 和 `dark`。它从 JSON 读取，通常是和应用放在一起的 `theme.json`：

```rust
use egui_component::theme::UiTheme;

// 嵌入到程序里，Web 上也能用。
let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json"))?;
// 或者在原生平台运行时从磁盘读取。
let ui_theme = UiTheme::from_json("assets/theme.json")?;

egui_component::set_theme(&cc.egui_ctx, ui_theme);
```

在应用启动时设置一次。组件从 egui 的 context 读取主题，并按 egui 的 visuals 当前的模式绘制，所以在亮色和暗色之间切换不需要做别的。自己绘制时，`egui_component::theme::current(ui)` 返回 `ui` 当前使用的 `Theme`。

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
| `shadow` | 阴影：`popover` 用于弹层、菜单、tooltip 和 toast，`dialog` 用于对话框、抽屉和窗口 |
| `button` | 每种按钮尺寸（`xs` 到 `lg`）的 `min_height`、`inner_margin`、`text_size`、`icon_size` 和 `icon_spacing` |
| `avatar` | 每种头像尺寸的大小 |

阴影就是 `egui::Shadow`：`offset`（向右、向下）、`blur`、`spread` 和 `color`。文件里的颜色写成 `[r, g, b, a]`，和 egui 内部一样已经乘过透明度，所以半透明的白色是 `[128, 128, 128, 128]`。

一个色阶有十级，从 `l0`（亮色模式下最浅的色调）到 `l9`，另外还有 `foreground`，用于画在实色 `l5` 到 `l7` 上的文字。样式在每个色阶里使用相同的级别，所以 `red` 的组件和 `primary` 的同一个组件看起来一致：

```rust
let red = theme::current(ui).colors.red;
let save = ButtonStyle::builder().build(ui);
let delete = ButtonStyle::builder().color(red).build(ui);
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

主题就是普通数据。克隆一份，改任何字段，再设置进去，之后组件就用新的主题绘制。本站首页就是这样切换主色的。

```rust
let mut changed = ui_theme.clone();
changed.light.corner_radius.md = 12.0;
changed.light.colors.primary = ui_theme.light.colors.blue;
egui_component::set_theme(ui.ctx(), changed);
```
