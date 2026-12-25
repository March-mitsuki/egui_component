---
title: 创建包
description: 从头到尾写一个小包，并发布到 crates.io。
---

这一页会做一个 `egcpkg_rating`：一排可以点的星星。名字按 `egcpkg_<name>` 的格式取，方便别人找到。

```sh
cargo new --lib egcpkg_rating
```

```text
egcpkg_rating/
├── Cargo.toml
├── ecml/
│   └── rating.ecml
└── src/
    ├── lib.rs
    └── package.rs
```

## 配置 Cargo.toml

```toml
[package]
name = "egcpkg_rating"
version = "0.6.0"
edition = "2024"
description = "Star ratings for egui_component."
license = "MIT"
keywords = ["egui", "egui_component"]

[features]
default = ["ecml"]
ecml = ["egui_component/ecml"]

[dependencies]
egui = "0.37"
egui_component = { version = "0.6.0", features = ["lucide_icon"] }
```

- 次版本号和它对应的 egui_component 相同。补丁号由你决定，随时可以发布修复；不兼容的改动留到下一个次版本。
- 把 ECML 放在 feature 后面，只用 Rust 的应用就不必编译它。
- 关键词 `egui_component` 能帮别人找到你的包。

## 编写 Rust API

先写一个能在任意 `Ui` 里使用的函数或类型。颜色从 `theme::current(ui)` 取，这样包会跟随应用的主题。

```rust
// src/lib.rs
use egui::{Response, Ui};
use egui_component::{
    components::icon_button::{IconButton, IconButtonStyle},
    icon::lucide,
    theme::{self, ButtonVariant},
};

#[cfg(feature = "ecml")]
mod package;
#[cfg(feature = "ecml")]
pub use package::package;

/// Five stars. A click on one sets `value`, from 1 to 5.
pub fn rating(ui: &mut Ui, value: &mut i32) -> Response {
    let colors = theme::current(ui).colors;
    ui.horizontal(|ui| {
        for star in 1..=5 {
            let color = if star <= *value { colors.orange } else { colors.gray };
            let style = IconButtonStyle::builder()
                .variant(ButtonVariant::Ghost)
                .color(color)
                .build(ui);
            let button = IconButton::new(lucide::STAR, format!("{star} of 5"));
            if ui.add(button.style(style)).clicked() {
                *value = star;
            }
        }
    })
    .response
}
```

如果你的包只提供 Rust API，到这里就写完了，可以直接看[发布](#发布)。

## 加上 ECML 部分

在 `impl` 块上写 `#[ecml::widgets]` 并标记里面的控件。它会生成 `Rating::package()`，包含这些控件和文件夹里的所有 `.ecml` 文件。

```rust
// src/package.rs
use egui::{Response, Ui};
use egui_component::ecml::{self, Cx, Package};
use std::any::Any;

pub fn package<S: 'static>() -> Package<S> {
    Rating::package()
}

struct Rating;

#[ecml::widgets(dir = "ecml")]
impl Rating {
    #[widget(handlers(on_change: Option<fn()>))]
    fn rating(ui: &mut Ui, cx: &mut Cx<impl Any>, #[model] value: i32) -> Response {
        let mut new = value;
        let response = crate::rating(ui, &mut new);
        if new != value {
            cx.set("value", new);
            cx.call("on_change");
        }
        response
    }
}
```

- `cx` 后面的参数就是 prop。标了 `#[model]` 的可以用 `cx.set` 写回。
- `Cx<impl Any>` 代表应用的状态，它的类型你无从知道，需要的东西都通过 prop 传入。
- 如果你的包依赖另一个包，在 `dir` 后面加上 `depends = other_package::package()`。

然后写应用要引入的组件。它声明 prop，再转交给控件：

```ecml
<!-- ecml/rating.ecml -->
define Props {
    value: &mut i32,
    on_change: Option<fn()>,
}
<x-rating :value="value" :on_change="on_change" />
```

`<x-rating>` 这个标签只能在包内使用。应用这样写：

```ecml
import Rating from "egcpkg_rating/rating.ecml"

<Rating :value="stars" :on_change="save" />
```

## 试一试

给包加一个 example，并在应用里用路径依赖它。Debug 构建中，保存包里的 `.ecml` 文件会立即更新正在运行的应用；release 和 Web 构建会把文件嵌入进去。

## 发布

```sh
cargo publish
```

发布之前请检查：

- `cargo package --list` 的结果里有 `ecml/` 下的文件；
- 如果有 `ecml` feature，加上 `--no-default-features` 也能编译；
- 如果想支持 Web，能为 `wasm32-unknown-unknown` 编译；
- README 里写明对应哪个 egui_component 和 egui。

发布到 crates.io 之后，[告诉我们](community.md)，我们会把它列在这里。

想参考一个完整的包，可以看 [egcpkg_dnd](https://github.com/March-mitsuki/egui_component/tree/main/egcpkg_dnd) 的源码。
