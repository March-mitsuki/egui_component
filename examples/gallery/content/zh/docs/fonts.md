---
title: 字体
description: 使用 egui 默认字体，或加入自己的字体：支持全部字重、其他文字的回退字体，以及运行时下载的字体。
---

## 字体存在 context 里

字体和主题一样属于 egui 的 `Context`。egui 自己的字体表就是唯一的字体目录：可以用 `font::add` 放字体进去，也可以用 egui 的 `ctx.set_fonts` 和 `ctx.add_font`，再按名字挑出组件要用的字体。改动在下一个 pass 开始时生效，不需要每帧调用什么。一个字体都没加时，组件用 egui 的默认字体。

```rust
use egui_component::font::{self, FontFace};

font::add(ctx, "Inter", FontFace::new(inter_bytes))?;
font::add(ctx, "Noto Sans SC", FontFace::new(cjk_bytes).index(2))?;
font::set_default(ctx, ["Inter", "Noto Sans SC"]);
```

## 加入一个字体族

字体文件由你自己读取，可以来自磁盘、程序本身或网络，然后把字节交过来：`Vec<u8>`、`include_bytes!(..)` 或共享的 `Blob` 都可以。字节是共享的，不会复制。每次 `add` 往字体族里放一个字体，按文件声明的字重和样式归位；`set_family` 一次替换整个字体族：

```rust
font::set_family(ctx, "Inter", [
    FontFace::new(regular_bytes),
    FontFace::new(bold_bytes),
])?;
ctx.request_repaint(); // 后台加载完后唤醒空闲的应用
```

带 `wght` 轴的可变字体能画出所有字重，一个文件就是从 Thin 到 Black 的整个字体族。重复加同一个字体不会有任何改动，所以每帧调用 `add` 也很便宜。`font::remove(ctx, "Inter")` 可以移除一个字体族。

## 默认字体和回退

`set_default` 按先后顺序列出组件使用的字体：前一个缺的字，比如中文或日文，由后一个来画。

```rust
// 一个字体集合文件只读一次，里面的字体共享字节。仅原生平台。
let cjk = FontFace::from_path("/fonts/NotoSansCJK-VF.otf.ttc")?;
font::add(ctx, "Noto Sans SC", cjk.clone().index(2))?; // 第 2 个字体：简体中文
font::set_default(ctx, ["Inter", "Noto Sans SC"]);
```

不调 `set_default` 时，组件按加入顺序使用所有用 `add` 加入的字体族。名字也可以是你的应用自己放进 egui 字体表的字体的 key，比如 egui 自带的 `"Hack"`：`set_default(ctx, ["MyFont", "Noto Sans SC"])`。

CJK 字体集合里的各个字体覆盖相同的字符，但按各地区的写法绘制（Noto Sans CJK 中：0 日文、1 韩文、2 简体中文、3 繁体中文、4 香港）。请用和界面语言一致的那个。本站会随页面语言切换。

## 使用字体族

文字样式可以指定字体族，`None` 就是默认字体：

```rust
let mut style = TextStyle::builder().build(ui);
style.font_family = Some("Noto Sans SC".into());
ui.add(Text::new("你好").style(style));
```

先用指定的字体族，缺的字由默认字体补上；没加载的名字直接用默认字体。自己用 egui 排版文字时，在 UI 过程中取得字体族：

```rust
let family = font::egui_family(ui.ctx(), Some("Inter"), FontWeight::Bold, false);
let font = egui::FontId::new(16.0, family);
```

## egui 原生控件

egui 的 `Proportional` 和 `Monospace` 默认保持原样，所以 `ui.label` 仍用 egui 的字体。想让 egui 原生控件也用你的字体，就把它们放到 egui 字体族的最前面，egui 自带的字体留在后面补缺字：

```rust
font::set_egui_family(ctx, egui::FontFamily::Proportional, ["Inter", "Noto Sans SC"]);
font::set_egui_family(ctx, egui::FontFamily::Monospace, ["JetBrains Mono", "Noto Sans SC"]);
```

egui 的字体族不分字重，所以放进去的是每个字体的常规字重。Markdown 里的代码和 `code` 组件用的是「egui 的 `Monospace` + 默认字体」，所以即使不动 `Monospace`，注释里的中文也能显示。

## 应用自己的 `ctx.set_fonts`

如果应用之后用 `ctx.set_fonts` 换掉了 egui 的字体表，以应用的新表为准：用 `font::add` 加的字体如果不在新表里就没了，`set_egui_family` 的改动也一样。默认字体对组件仍然有效，会从新表里重新挑。请在字体变化时调用 `ctx.set_fonts`，不要每帧调用，否则它和组件会来回覆盖对方的改动。

## Web 上

读取文件和系统字体（`FontFace::from_path`、`FontFace::system`）只在原生平台可用。在浏览器里，请自己下载字体字节，比如用 `ehttp`，下载完成后交给 `FontFace::new`。

> [!NOTE]
> 上伸部很高的字体（很多 CJK 字体都是这样）在图标旁边会显得偏低。`FontFace::new(bytes).y_offset(-0.1)` 可以把字形往上移，而不改变行高。
