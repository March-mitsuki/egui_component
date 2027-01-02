# egui_component

[![Crates.io](https://img.shields.io/crates/v/egui_component.svg)](https://crates.io/crates/egui_component)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

<br/>
<div align="center">
<a href="https://march-mitsuki.github.io/egui_component/"><img src="https://raw.githubusercontent.com/March-mitsuki/egui_component/refs/heads/main/images/logo.png" width="400" alt="egui_component"></a>

<br/>

👉 [在线演示与开发文档](https://march-mitsuki.github.io/egui_component/) 👈

<br/>

[English](README.md) | [中文](README.zh.md)
</div>

egui_component 是一个专为 [egui](https://github.com/emilk/egui) 打造的现代化、非侵入式组件库。

egui_component 不绑定特定的应用框架。你可以在**任何**支持 egui 的框架中使用它，包括 `eframe` 和 `bevy`。

![egui_component 浅色模式截图](images/kv_light_zh.png)

![egui_component 深色模式截图](images/kv_dark_zh.png)

## 🚀 特性

- **🧩 非侵入式**：不修改全局 `Visuals`，可与原生 egui 控件及其他 egui 组件库一起使用。
- **✨ 现代设计**：精心设计的组件样式。开箱即用，轻松提升应用的视觉质感。
- **🎨 灵活的样式系统**：各组件的样式彼此独立，你可以自由定制每个组件的外观。官方[主题生成器](https://march-mitsuki.github.io/egui_component/zh/theme-generator)还能帮你快速创建自己的品牌色板。
- **🌓 深浅色模式**：内置深色与浅色模式，支持随时切换。

## 支持的 egui 版本

| `egui_component` | 支持的 egui 版本 |
| --- | --- |
| 0.8.x | 0.38 |
| 0.7.x | 0.38 |
| 0.6.x | 0.37 |
| 0.5.x | 0.37 |
| 0.4.x | 0.37 |
| 0.3.x | 0.34 |
| 0.2.x | 0.34 |

## 📦 安装

### 稳定版（从 crates.io 安装）

在 `Cargo.toml` 中添加以下依赖：

```toml
[dependencies]
egui_component = "0.8.0"
```

### 开发版（从 main 分支安装）

在 `Cargo.toml` 中添加以下依赖：

```toml
egui_component = { git = "https://github.com/March-mitsuki/egui_component", branch = "main" }
```

### 可选 Feature

| Feature | 功能 |
| --- | --- |
| `calendar` | 日历（`calendar`）和日期选择器（`date_picker`）组件，引入 `time` |
| `code` | 支持语法高亮的 `code` 组件，引入 `syntect` |
| `lucide_icon` | 完整的 Lucide SVG 图标集 |
| `ecml` | 实验性的 ECML 标记语言运行时 |
| `markdown` | 按主题渲染 Markdown 文档，支持自定义元素映射，引入 `pulldown-cmark`。详见 [MARKDOWN_DESIGN.zh.md](MARKDOWN_DESIGN.zh.md) |
| `full` | 以上全部功能 |

```toml
egui_component = { version = "0.8.0", features = ["full"] }
```

### 日历组件（可选）

`calendar` 和 `date_picker` 组件依赖日期库 [`time`](https://crates.io/crates/time)，使用时需启用 `calendar` feature：

```toml
egui_component = { version = "0.8.0", features = ["calendar"] }
```

未启用该 feature 时，`egui_component` 不会编译这两个组件，也不会引入 `time` 依赖。

### 代码组件（可选）

`code` 组件通过 `egui_extras` 的 [`syntect`](https://crates.io/crates/syntect) feature 实现语法高亮。由于这项依赖体积较大，使用该组件时需显式启用 `code` feature：

```toml
egui_component = { version = "0.8.0", features = ["code"] }
```

### 图片加载器

`egui_component` 仅启用 `egui_extras` 的 SVG 加载器，用于渲染内置图标。请在初始化时调用一次 `egui_extras::install_image_loaders(ctx)`。

如果需要加载其他图片，例如在 `avatar` 组件中通过 `http(s)://` 或 `file://` 加载头像，请在你**自己的**项目的 `egui_extras` 依赖中启用相应的加载器：

```toml
egui_extras = { version = "0.38", features = ["http", "file", "image"] }
# 或启用全部加载器：
# egui_extras = { version = "0.38", features = ["all_loaders"] }
```

### Lucide 图标（可选）

启用 `lucide_icon` feature 即可使用完整的 Lucide SVG 图标集：

```toml
egui_component = { version = "0.8.0", features = ["lucide_icon"] }
```

```rust
use egui_component::icon::lucide;

let heart = lucide::HEART;
let arrow = lucide::get("arrow-down").unwrap();
// lucide::NAMES 包含上游图标集中的所有图标名称。
```

这些图像源可以直接传给现有的图标和按钮组件。SVG 图标采用白色描边，方便通过 egui 的 `tint` 设置颜色，透明填充区域则保持不变。

未启用该 feature 时，仅编译原有的 `icon::ICONS` 图标集。

请在初始化时调用一次 `egui_extras::install_image_loaders(ctx)` 以支持 SVG 渲染。

所有图标均随 crate 分发，构建和运行时都无需额外下载。

## 📝 快速开始

`egui_component` 沿用 egui 的即时模式（Immediate Mode）设计。如果你已经熟悉 egui，就能很快上手。

```rust
use egui_component::components::button::{Button, ButtonStyle};
use egui_component::theme::{ButtonSize, ButtonVariant, UiTheme};

// 1. 在应用启动时设置一次主题。组件从 egui 的 context 读取主题，
// 并按 egui 的 visuals 当前的亮色或暗色模式绘制。
//
// 本示例假定你已有一个有效的 theme.json 文件。
// 如果还没有，可以用主题生成器创建：
// https://march-mitsuki.github.io/egui_component/zh/theme-generator
fn setup(ctx: &egui::Context) {
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();
    egui_component::set_theme(ctx, ui_theme);
}

// 2. 像添加 egui 自带控件一样添加组件。
fn my_page(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        if ui.add(Button::new("Solid")).clicked() {
            println!("Solid button clicked!");
        }

        for (text, variant) in [
            ("Surface", ButtonVariant::Surface),
            ("Outline", ButtonVariant::Outline),
            ("Ghost", ButtonVariant::Ghost),
        ] {
            let style = ButtonStyle::builder().variant(variant).build(ui);
            ui.add(Button::new(text).style(style));
        }
    });
}
```

## 📖 示例

更多示例请查看 [examples/](examples/) 目录。你可以在[在线 Gallery](https://march-mitsuki.github.io/egui_component/) 中体验各个组件，也可以在仓库根目录运行桌面版：

```sh
cargo run -p egui-component-gallery
```

浏览器版的本地运行与构建方法见[贡献指南](CONTRIBUTING.zh.md#开发环境)。

### 在 Bevy 中使用 egui_component

请查看 [examples/bevy](examples/bevy/) 目录。

### 动态字体

字体和主题一样属于 egui 的 `Context`，egui 自己的字体表就是唯一的字体目录。应用可以使用 egui 的默认字体，可以用 `font::add` 加入内嵌或下载的字体字节，也可以用 egui 自己的 `ctx.set_fonts` / `ctx.add_font` 放字体进去；然后由 `font::set_default` 按名字从两者中挑出组件使用的字体。改动在下一个 pass 开始时生效，不需要每帧调用什么。

```rust,ignore
use egui_component::font::{self, FontFace, FontWeight};

// 应用下载或读取字体数据后：
font::set_family(ctx, "Inter", [FontFace::new(regular_bytes), FontFace::new(bold_bytes)])?;

// 字体集合文件只读一次，里面的字体共享字节。仅限原生平台。
let cjk = FontFace::from_path("/path/to/NotoSansCJK-VF.otf.ttc")?;
font::add(ctx, "Noto Sans SC", cjk.index(2).y_offset(-0.07))?; // 索引 2 对应简体中文
font::set_default(ctx, ["Inter", "Noto Sans SC"]); // 缺字时的回退顺序
ctx.request_repaint(); // 异步加载完成后唤醒空闲的应用。

// 可选：让 egui 原生控件也用这些字体（常规字重）。
font::set_egui_family(ctx, egui::FontFamily::Proportional, ["Inter", "Noto Sans SC"]);

// 在 UI pass 中，自己排版的文字：
let family = font::egui_family(ui.ctx(), Some("Inter"), FontWeight::Bold, false);
```

`font::add` 往字体族里放一个字体，`font::set_family` 替换整个字体族，`font::remove` 移除字体族。重复加同一个字体不会有改动。不调 `font::set_default` 时，组件按加入顺序使用所有用 `font::add` 加入的字体族。`set_default` 里的名字也可以是应用自己放进 egui 字体表的字体的 key，比如 egui 自带的 `"Hack"`。

字体字节共享而不复制：`FontFace::new` 接受 `Vec<u8>`、`include_bytes!(..)` 或共享的 `Blob`。要使用字体集合（`.ttc`/`.otc`）中的多个字体，克隆同一个 face 再设置 `index` 即可。带 `wght` 轴的可变字体可以画出轴上的所有字重，一个文件就能提供从 Thin 到 Black 的整个字体族。

egui 的 `Proportional` 和 `Monospace` 默认保持原样，只有 `font::set_egui_family` 会改动它们。Markdown 中的代码和 `code` 组件用「egui 的 `Monospace` + 默认字体」绘制，所以无论如何都能显示中日韩（CJK）字符。

如果应用之后用 `ctx.set_fonts` 换掉 egui 的字体表，以应用的新表为准：用 `font::add` 加的字体如果不在新表里就没了，`set_egui_family` 的改动也一样；默认字体对组件仍然有效，会从新表里重新挑选。请在字体变化时调用 `ctx.set_fonts`，不要每帧调用。

在 Noto Sans CJK 这类中日韩字体集合中，各个字体面覆盖的字符相同，但会按地区使用不同的字形。Noto Sans CJK 的字体面索引如下：

| 索引 | 语言 / 地区 |
| --- | --- |
| 0 | 日文 |
| 1 | 韩文 |
| 2 | 简体中文 |
| 3 | 繁体中文 |
| 4 | 香港 |

建议加入与界面语言对应的字体面。其他语言的字体面可以用不同的名字加入，需要时通过文本样式的 `font.family` 字段选用。

egui 会将整个行框（从上伸部到下伸部）垂直居中。中日韩字体在拉丁字母上方通常留有比下方多得多的空白，因此与图标或其他字体并排时，字母可能显得偏低。`FontFace::y_offset(factor)` 会把字体面的字形向下移动字号的 `factor` 倍，负值则向上移动，不影响行高和布局。对于 Noto Sans CJK，约 `-0.07` 可以让拉丁大写字母在视觉上居中。

从文件或系统加载字体（`FontFace::from_path`、`FontFace::system`）仅支持原生平台。Web 应用应直接提供字体字节。

Gallery 的[字体指南](https://march-mitsuki.github.io/egui_component/zh/docs/fonts)介绍了字体切换、缺字回退和运行时加载字体数据。

### Markdown（可选）

启用 `markdown` feature，即可使用你的主题和组件渲染 Markdown 文档。

```sh
cargo run --features markdown --example md_hello_world
```

更多示例：

- `md_component_mapping` — 自定义指定 Markdown 元素的渲染方式，用法类似 MDX 的 `components` API。还需启用 `code` feature。
- `md_live_editor` — 编辑 Markdown 时实时预览渲染效果。
- `md_outline` — 为文档添加目录，并由应用处理页面之间的链接。
- `md_includes` — 在代码块中展示经过编译器检查的源文件。
- `md_ecml` — 使用 `Builder::load_markdown` 加载包含 ECML 的 `.md` 文件。还需启用 `ecml` feature。
- `ecml_md_mapping` — 在 ECML 模板中使用 `<markdown>` 渲染 Markdown，并通过 `Builder::markdown_element` 指定用于渲染标题、引用和列表项的 ECML 组件。还需启用 `ecml` feature。

设计细节见 [MARKDOWN_DESIGN.zh.md](MARKDOWN_DESIGN.zh.md)。

### ECML（可选）

启用 `ecml` feature 后，你可以使用与组件模块同名的标签来声明界面。原生平台的 Debug 构建还支持热更新模板，同时保留 Rust 状态。

```sh
cargo run --features ecml --example ecml_hello_world
```

示例运行后，试着编辑 `examples/ecml_hello_world/counter.ecml`。

ECML 目前是**实验性原型**。语法说明和交互式演示见 Gallery 的 [ECML 页面](https://march-mitsuki.github.io/egui_component/zh/ecml/introduction)。接入方式与热更新说明见 [ECML 示例指南](examples/ecml_hello_world/README.md)。

## 🌍 谁在使用 egui_component？

- [ChiyoCast](https://chiyocast.com) — 为新一代主播打造的云原生直播软件。

你的项目也在使用 egui_component 吗？欢迎提交 Issue，让我们把它加入这份列表！

## 参与贡献

欢迎参与贡献！详见[贡献指南](CONTRIBUTING.zh.md)。

## 📄 许可证

本仓库及其包含的所有包均以 **MIT 许可证**发布。
