---
title: 字体
description: 使用 egui 默认字体，或加载自己的字体：支持全部字重、其他文字的回退字体，以及运行时下载的字体。
---

## 字体管理器

组件会请求一个字体族和字重，比如 Regular 或 SemiBold，由 `FONT_MANAGER` 找到要绘制的字形。没有加载字体时使用 egui 的默认字体。每帧在绘制组件前调用一次 `apply`，让上一帧之后加载的字体生效：

```rust
use egui_component::consts::FONT_MANAGER;

fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    FONT_MANAGER.apply(ui.ctx());
    // ...组件
}
```

## 加载一个字体族

字体文件由你自己读取，可以来自磁盘、程序本身或网络，然后把字节交给管理器。字节是共享的，不会复制：

```rust
use egui_component::consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER};
use std::sync::Arc;

FONT_MANAGER.replace_family(DEFAULT_FONT_FAMILY_ALIAS, &[
    (Arc::new(regular_bytes), 0),
    (Arc::new(bold_bytes), 0),
])?;
ctx.request_repaint(); // 后台加载完后唤醒空闲的应用
```

带 `wght` 轴的可变字体能画出所有字重，一个文件就是从 Thin 到 Black 的整个字体族。

## 其他文字的回退

主字体没有的文字，比如中文或日文，会用回退链里的字体族绘制：

```rust
// 一个字体集合文件只读一次，里面的字体共享字节。仅原生平台。
let cjk = FontManager::read_file("NotoSansCJK-VF.otf.ttc")?;
FONT_MANAGER.load_from_bytes("cjk", cjk.clone(), 2)?; // 第 2 个字体：简体中文
FONT_MANAGER.set_fallback_chain(&["cjk"]);
```

CJK 字体集合里的各个字体覆盖相同的字符，但按各地区的写法绘制（Noto Sans CJK 中：0 日文、1 韩文、2 简体中文、3 繁体中文、4 香港）。把和界面语言一致的字体放在前面。本站会随页面语言切换。

## 使用字体族

文字样式会指定字体族，不修改就是默认字体族：

```rust
let style = TextStyle {
    font_family: "cjk".into(),
    ..TextStyle::from_theme(ui, TextVariant::Body)
};
ui.add(Text::new("你好").style(style));
```

直接用 egui 绘制时，在 UI 过程中取得字体族：

```rust
let family = FONT_MANAGER.get_egui_font_family(ctx, DEFAULT_FONT_FAMILY_ALIAS, FontWeight::Bold, false);
```

## Web 上

读取文件和系统字体只在原生平台可用。在浏览器里，请自己下载字体字节，比如用 `ehttp`，下载完成后传给 `replace_family` 或 `load_from_bytes`。

> [!NOTE]
> 上伸部很高的字体（很多 CJK 字体都是这样）在图标旁边会显得偏低。`FONT_MANAGER.set_y_offset_factor(family, -0.1)` 可以把字形往上移，而不改变行高。
