# egui_component

[![Crates.io](https://img.shields.io/crates/v/egui_component.svg)](https://crates.io/crates/egui_component)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

<br/>
<div align="center">
<a href="https://march-mitsuki.github.io/egui_component/"><img src="https://raw.githubusercontent.com/March-mitsuki/egui_component/refs/heads/main/images/logo.png" width="400"></a>

<br/>

👉 [实际案例 & 开发文档](https://march-mitsuki.github.io/egui_component/) 👈

<br/>

[English](README.md) | [中文](README.zh.md)
</div>

**egui_component** 是一个专为 [egui](https://github.com/emilk/egui) 打造的现代化、非侵入式组件库。

egui_component 只依赖 egui 核心库。所以你可以在**任何**可以运行 egui 的框架中使用 egui_component。例如 `eframe` 或者 `bevy`。

![egui_component light screenshot](images/kv_light.png)

![egui_component dark screenshot](images/kv_dark.png)

## 🚀 特性

- **🧩 非侵入式 (Non-Intrusive)**：不接管全局 `Visuals`，可以与原生 egui 控件、其他 egui 组件库完美并存。
- **✨ 现代样式**： 开箱即用的现代组件样式，提升应用视觉质感。
- **🎨 灵活的样式系统**：高度解耦，每个组件的视觉属性均可完全自定义。并提供一个官方的[样式生成器](https://march-mitsuki.github.io/egui_component/theme-generator)供你快速构建你自己的品牌色板。
- **🌓 颜色模式友好**：原生支持深色/浅色模式切换。

## 支持的 egui 版本

| `egui_component` | 支持的 egui 版本 |
| --- | --- |
| 0.5.x | 0.37 |
| 0.4.x | 0.37 |
| 0.3.x | 0.34 |
| 0.2.x | 0.34 |

## 📦 安装

### 稳定版 (从 crates.io 中安装)
将以下依赖添加到你的 `Cargo.toml` 文件中：

```toml
[dependencies]
egui_component = "0.5.0"
```

### 先行版 (直接添加我们的 main branch)
将以下依赖添加到你的 `Cargo.toml` 文件中：

```toml
egui_component = { git = "https://github.com/March-mitsuki/egui_component", branch = "main" }
```

### 可选 feature

| Feature | 提供的功能 |
| --- | --- |
| `calendar` | `calendar` 和 `date_picker` 组件（引入 `time`） |
| `code` | 带语法高亮的 `code` 组件（引入 `syntect`） |
| `lucide_icon` | 完整的 Lucide SVG 图标集 |
| `ecml` | 实验性的 ECML 标记语言运行时 |
| `markdown` | 用主题绘制 Markdown 文档，可映射元素（引入 `pulldown-cmark`），见 [MARKDOWN_DESIGN.zh.md](MARKDOWN_DESIGN.zh.md) |
| `full` | 以上全部 |

```toml
egui_component = { version = "0.5.0", features = ["full"] }
```

### 可选日历组件

`calendar` 和 `date_picker` 依赖日期库 [`time`](https://crates.io/crates/time)，因此放在 `calendar` feature 之后：

```toml
egui_component = { version = "0.5.0", features = ["calendar"] }
```

未启用该 feature 时，这两个组件和 `time` 依赖都不会被编译。

### 可选代码组件

带语法高亮的 `code` 组件依赖开启了 [`syntect`](https://crates.io/crates/syntect) 的 `egui_extras`，体积较大，因此放在 `code` feature 之后：

```toml
egui_component = { version = "0.5.0", features = ["code"] }
```

### 图片加载器

`egui_component` 只启用 `egui_extras` 的 SVG 加载器，供内置图标使用。初始化时调用一次 `egui_extras::install_image_loaders(ctx)`。如需加载其他图片，例如 `avatar` 通过 `http(s)://` 或 `file://` 加载的头像，请在你自己的 `egui_extras` 依赖中启用对应的加载器：

```toml
egui_extras = { version = "0.37", features = ["http", "file", "image"] }
# 或启用全部加载器：
# egui_extras = { version = "0.37", features = ["all_loaders"] }
```

### 可选 Lucide 图标

启用 `lucide_icon` feature 即可使用完整的 Lucide SVG 图标集：

```toml
egui_component = { version = "0.5.0", features = ["lucide_icon"] }
```

```rust
use egui_component::icon::lucide;

let heart = lucide::HEART;
let arrow = lucide::get("arrow-down").unwrap();
// lucide::NAMES 包含所有上游图标名称。
```

这些图像源可以直接传给现有图标和按钮组件。SVG 描边使用白色，支持 egui
的 tint 着色，透明填充保持不变。不开启 feature 时，只编译现有的 `icon::ICONS`。
初始化时调用一次 `egui_extras::install_image_loaders(ctx)` 以支持 SVG 渲染。
图标随 crate 分发，构建和运行时均不需要下载。

## 📝 快速开始

`egui_component` 遵循 egui 的立即模式（Immediate Mode）设计哲学。如果你熟悉 egui，上手将非常自然。

```rust
use egui_component::components::button;
use egui_component::theme::{UiTheme, ColorMode};

fn my_page(ui: &mut egui::Ui) {
    // 1. 加载主题配置 (建议在应用初始化时加载一次并存储在全局或持久化状态中)
    // 示例代码假定你有一个合法的 theme.json
    // 如果你还没有，那么可以使用我们的样式生成器生成一个:
    // https://march-mitsuki.github.io/egui_component/zh/theme-generator
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();

    // 2. 选择当前使用的颜色模式（例如使用暗色主题）
    let theme = &ui_theme.dark;

    ui.horizontal(|ui| {
        // 使用内置的预设样式快速渲染并处理交互
        if button::render(ui, "Solid", button::Style::new_solid_md(theme), Default::default()).clicked() {
            println!("Solid button clicked!");
        }

        button::render(ui, "Surface", button::Style::new_surface_md(theme), Default::default());
        button::render(ui, "Outline", button::Style::new_outline_md(theme), Default::default());
        button::render(ui, "Ghost", button::Style::new_ghost_md(theme), Default::default());
    });
}
```

## 📖 示例

更多示例请查看 [examples/](examples/) 目录。可以通过[在线 Gallery](https://march-mitsuki.github.io/egui_component/)体验组件，也可以在仓库根目录运行桌面版：

```sh
cargo run -p egui-component-gallery
```

浏览器版的本地运行与构建方法见[贡献指南](CONTRIBUTING.zh.md#开发环境)。

### 在 bevy 中使用

请查看 [examples/bevy](examples/bevy/) 目录。

### 动态字体

应用可以使用 egui 默认字体，也可以通过 `FONT_MANAGER` 加载内嵌字体或运行时获取的字体字节。每帧在 egui UI pass 中、渲染组件之前调用 `FONT_MANAGER.apply(ctx)`；字体查询方法也应在 UI pass 中调用。

```rust,ignore
use egui_component::consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER};
use egui_component::font::{manager::FontManager, weight::FontWeight};
use std::sync::Arc;

// 应用完成下载或读取字体后，将字节交给管理器：
FONT_MANAGER.replace_family(DEFAULT_FONT_FAMILY_ALIAS, &[
    (Arc::new(regular_bytes), 0),
    (Arc::new(bold_bytes), 0),
])?;
// 同一个合集文件只读取一次，各字形共享这份字节
let cjk = FontManager::read_file("/path/to/NotoSansCJK-VF.otf.ttc")?; // native only
FONT_MANAGER.load_from_bytes("cjk", cjk.clone(), 2)?; // face 2: Simplified Chinese
FONT_MANAGER.set_fallback_chain(&["cjk"]);
FONT_MANAGER.set_y_offset_factor("cjk", -0.07); // 让 CJK 字形画得稍高一些。
ctx.request_repaint(); // 异步加载完成后唤醒空闲的应用。

// 在 UI pass 中，渲染组件之前：
FONT_MANAGER.apply(ctx);
let family = FONT_MANAGER.get_egui_font_family(ctx, DEFAULT_FONT_FAMILY_ALIAS, FontWeight::Bold, false);
```

使用 `replace_family` 替换整个字体族，使用 `load_from_bytes` 添加或替换单个字体，使用 `set_fallback_chain` 配置缺字回退。等宽文字同样会回退：egui 的等宽字体之后，依次是默认字体族和回退链中各字体族的 Regular 字重，所以代码块和 `code` 组件也能显示中日韩文字。字体字节是共享的，不会被复制：用 `Arc` 包装后传入；要按索引登记一个合集（`.ttc`/`.otc`）里的多个字形，克隆同一份即可。带 `wght` 轴的可变字体可以绘制所有字重，一个文件就能为字体族提供从 Regular 到 Bold 的各种粗细。可通过 `remove_face` 或 `remove_family` 删除字体。异步加载完成后调用 `ctx.request_repaint()`，让应用显示更新。

Noto Sans CJK 这类中日韩字体合集，各个字形覆盖的字符相同，但按不同地区的写法绘制（Noto Sans CJK：0 日文、1 韩文、2 简体中文、3 繁体中文、4 香港）。把与界面语言一致的字形登记为默认字体族，或放在回退链首位；其他语言的字形各自登记一个名字，需要时通过文本样式的 `font_family` 选用。

egui 会把一行的整个高度（从上伸部到下伸部）居中，中日韩字体的字母上方往往比下方留白多得多，放在图标和其他字体旁边就会显得偏低。`set_y_offset_factor(family, factor)` 把字体族的字形向下移动字号的 `factor` 倍，负数则向上移动；不论这个字体族在哪里绘制（包括作为回退字体）都会生效，行高和布局保持不变。Noto Sans CJK 设为 `-0.07` 左右可让大写字母居中；设为 `0.0` 取消偏移。

文件和系统字体加载仅支持原生平台；Web 应用请传入字体字节。应用已有的字体可通过 `FontManager::with_base_fonts` 或 `set_base_fonts` 提供，之后统一由该管理器更新 Context 字体。

Gallery 的[字体指南](https://march-mitsuki.github.io/egui_component/zh/docs/fonts)介绍字体切换、缺字回退和运行时加载字体数据。

### Markdown（可选）

启用 `markdown` feature，可用主题和组件绘制 Markdown 文档。

```sh
cargo run --features markdown --example md_hello_world
```

更多例子：`md_component_mapping` 像 MDX 的 `components` 一样自己绘制指定元素（还需要 `code` feature）；`md_live_editor` 边输入边预览；`md_outline` 加上目录，并由应用处理页面之间的链接；`md_includes` 让代码块显示编译器检查过的文件；`md_ecml`（还需要 `ecml` feature）用 `Builder::load_markdown` 加载写有 ECML 的 `.md` 文件；`ecml_md_mapping`（还需要 `ecml` feature）在 ECML 模板里用 `<markdown>` 绘制 Markdown，其中的标题、引用和列表项由 `Builder::markdown_element` 映射的 ECML 组件绘制。设计说明见 [MARKDOWN_DESIGN.zh.md](MARKDOWN_DESIGN.zh.md)。

### ECML（可选）

启用 `ecml` feature，可使用与组件模块同名的标签声明界面，并在原生 Debug 应用中热更新模板、保留 Rust 状态。

```sh
cargo run --features ecml --example ecml_hello_world
```

运行后编辑 `examples/ecml_hello_world/counter.ecml`。

这是**实验性**原型。语法及可交互 demo 见 Gallery 的 [ECML 页面](https://march-mitsuki.github.io/egui_component/zh/ecml/introduction)，接入方式与热更新见 [ECML 示例说明](examples/ecml_hello_world/README.md)。

## 🌍 谁在用 egui_component ?

- [ChiyoCast](https://chiyocast.com): 为次世代直播量身定制的云原生直播软件。

如果你也在用 egui_component, 欢迎提交 issue 添加你的项目到这里！

## 参与贡献

欢迎参与贡献，详见[贡献指南](CONTRIBUTING.zh.md)。

## 📄 LICENSE

本仓库及其包含的所有包均在 **MIT License** 下发布。
