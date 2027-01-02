---
title: 安装
description: 把 egui_component 加到 Rust 项目里，选择需要的可选 feature，并打开图片加载器。
---

## 添加依赖

在项目里运行下面的命令，或者自己把这一行加进 `Cargo.toml`：

```sh
cargo add egui_component
```

```toml
[dependencies]
egui_component = "0.8.0"
```

想跟进最新的改动，可以改为依赖 main 分支：

```toml
[dependencies]
egui_component = { git = "https://github.com/March-mitsuki/egui_component", branch = "main" }
```

## egui 版本

每个版本基于一个 egui 版本，你的应用请使用相同的 egui。

| egui_component | egui |
| --- | --- |
| 0.8.x | 0.38 |
| 0.7.x | 0.38 |
| 0.6.x | 0.37 |
| 0.5.x | 0.37 |
| 0.4.x | 0.37 |
| 0.3.x | 0.34 |
| 0.2.x | 0.34 |

## 可选 feature

核心组件不需要任何 feature。用到哪些就打开哪些：

```toml
egui_component = { version = "0.8.0", features = ["calendar", "lucide_icon"] }
```

| Feature | 增加 | 额外依赖 |
| --- | --- | --- |
| `calendar` | `calendar` 和 `date_picker` | `time` |
| `code` | 带语法高亮的 `code` | `syntect`，通过 `egui_extras` |
| `lucide_icon` | 全部 Lucide 图标，打包在 crate 里 | 无 |
| `markdown` | Markdown 文档和组件映射 | `pulldown-cmark` |
| `ecml` | ECML 标记语言运行时，目前是实验性的 | 无 |
| `full` | 以上全部 | 以上全部 |

不打开某个 feature 时，它的组件和依赖都不会被编译。

## 图片加载器

图标是 SVG 图片，所以 egui 需要图片加载器。在应用启动时调用一次：

```rust
egui_extras::install_image_loaders(&cc.egui_ctx);
```

egui_component 只打开了 `egui_extras` 的 SVG 加载器。要加载其他图片，比如从 URL 或文件加载 `avatar`，请在你自己的 `egui_extras` 依赖里打开对应的加载器：

```toml
egui_extras = { version = "0.38", features = ["http", "file", "image"] }
```

## 路由

本站使用的路由是单独的 crate `egui_component_router`，不依赖 egui。见[路由](routing.md)。

```sh
cargo add egui_component_router
```
