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
| 0.5.x | 0.37 |
| 0.4.x | 0.37 |
| 0.3.x | 0.34 |
| 0.2.x | 0.34 |

## 📦 安装

### 稳定版（从 crates.io 安装）

在 `Cargo.toml` 中添加以下依赖：

```toml
[dependencies]
egui_component = "0.5.1"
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
egui_component = { version = "0.5.1", features = ["full"] }
```

### 日历组件（可选）

`calendar` 和 `date_picker` 组件依赖日期库 [`time`](https://crates.io/crates/time)，使用时需启用 `calendar` feature：

```toml
egui_component = { version = "0.5.1", features = ["calendar"] }
```

未启用该 feature 时，`egui_component` 不会编译这两个组件，也不会引入 `time` 依赖。

### 代码组件（可选）

`code` 组件通过 `egui_extras` 的 [`syntect`](https://crates.io/crates/syntect) feature 实现语法高亮。由于这项依赖体积较大，使用该组件时需显式启用 `code` feature：

```toml
egui_component = { version = "0.5.1", features = ["code"] }
```

### 图片加载器

`egui_component` 仅启用 `egui_extras` 的 SVG 加载器，用于渲染内置图标。请在初始化时调用一次 `egui_extras::install_image_loaders(ctx)`。

如果需要加载其他图片，例如在 `avatar` 组件中通过 `http(s)://` 或 `file://` 加载头像，请在你**自己的**项目的 `egui_extras` 依赖中启用相应的加载器：

```toml
egui_extras = { version = "0.37", features = ["http", "file", "image"] }
# 或启用全部加载器：
# egui_extras = { version = "0.37", features = ["all_loaders"] }
```

### Lucide 图标（可选）

启用 `lucide_icon` feature 即可使用完整的 Lucide SVG 图标集：

```toml
egui_component = { version = "0.5.1", features = ["lucide_icon"] }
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
            let style = ButtonStyle::from_theme(ui, variant, None, ButtonSize::Md);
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

应用可以使用 egui 的默认字体，也可以通过 `FONT_MANAGER` 加载内嵌字体或运行时获取的字体字节。

在每次 egui UI pass 中，请先调用 `FONT_MANAGER.apply(ctx)`，再渲染组件。字体查询方法也应在 UI pass 中调用。

```rust,ignore
use egui_component::consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER};
use egui_component::font::{manager::FontManager, weight::FontWeight};
use std::sync::Arc;

// 应用下载或读取字体数据后，将字体字节传给管理器。
FONT_MANAGER.replace_family(DEFAULT_FONT_FAMILY_ALIAS, &[
    (Arc::new(regular_bytes), 0),
    (Arc::new(bold_bytes), 0),
])?;

// 字体合集文件只需读取一次，所有字体面共享同一份字节。
let cjk = FontManager::read_file("/path/to/NotoSansCJK-VF.otf.ttc")?; // 仅限原生平台
FONT_MANAGER.load_from_bytes("cjk", cjk.clone(), 2)?; // 索引 2 对应简体中文
FONT_MANAGER.set_fallback_chain(&["cjk"]);
FONT_MANAGER.set_y_offset_factor("cjk", -0.07); // 将中日韩字形稍微上移。
ctx.request_repaint(); // 异步加载完成后，唤醒空闲的应用。

// 在 UI pass 中、渲染组件之前调用：
FONT_MANAGER.apply(ctx);
let family = FONT_MANAGER.get_egui_font_family(ctx, DEFAULT_FONT_FAMILY_ALIAS, FontWeight::Bold, false);
```

使用 `replace_family` 替换整个字体族，使用 `load_from_bytes` 添加或替换单个字体面，使用 `set_fallback_chain` 配置缺字时的字体回退顺序。

等宽文本也支持字体回退。如果 egui 的等宽字体缺少某个字形，字体管理器会先查找默认字体族，再依次查找回退链中各字体族的 Regular 字重。因此，代码块和 `code` 组件也能显示中日韩（CJK）文字。

字体字节可以共享，无需复制。传入字体字节前，先用 `Arc` 包装。如果要按索引注册同一个字体合集（`.ttc` 或 `.otc`）中的多个字体面，只需克隆同一个 `Arc`。

带有 `wght` 轴的可变字体支持多种字重。一个文件就能为整个字体族提供从 Regular 到 Bold 的多种粗细。

使用 `remove_face` 或 `remove_family` 可以移除单个字体面或整个字体族。异步加载完成后，调用 `ctx.request_repaint()` 让应用显示更新后的字体。

在 Noto Sans CJK 这类中日韩字体合集中，各个字体面覆盖相同的字符，但会按不同地区的书写习惯显示对应的字形。Noto Sans CJK 的字体面索引如下：

| 索引 | 语言或地区 |
| --- | --- |
| 0 | 日文 |
| 1 | 韩文 |
| 2 | 简体中文 |
| 3 | 繁体中文 |
| 4 | 香港 |

建议将与界面语言对应的字体面注册为默认字体族，或放在回退链首位。其他语言的字体面可以分别注册到不同的名称下，需要时通过文本样式的 `font_family` 属性选用。

egui 会将整行文字从上伸部到下伸部的区域垂直居中。中日韩字体中的拉丁字母上方往往比下方留白更多，因此与图标或其他字体并排显示时，字母看起来会偏低。

`set_y_offset_factor(family, factor)` 将指定字体族的字形向下移动字号的 `factor` 倍，负值表示向上移动。该偏移在所有使用该字体族的地方都会生效，包括用作回退字体时，且不改变行高和布局。

对于 Noto Sans CJK，将偏移系数设为 `-0.07` 左右，通常能让大写拉丁字母在视觉上更居中。设为 `0.0` 即可取消偏移。

仅原生平台支持从文件或系统加载字体。Web 应用请直接传入字体字节。

如果应用已有自己的字体配置，可以通过 `FontManager::with_base_fonts` 或 `set_base_fonts` 将其交给字体管理器，之后由管理器统一更新 egui `Context` 的字体配置。

Gallery 的[字体指南](https://march-mitsuki.github.io/egui_component/zh/docs/fonts)介绍了如何切换字体、配置缺字回退，以及在运行时加载字体数据。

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
