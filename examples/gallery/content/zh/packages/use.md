---
title: 使用包
description: 安装包、选对版本，并在 Rust 或 ECML 里使用。
---

## 安装

```sh
cargo add egcpkg_dnd
```

选择和你的 egui_component 次版本号相同的包。官方包和主 crate 一起发布，请使用完全相同的版本。

```toml
[dependencies]
egui = "0.37"
egui_component = { version = "0.6.1", features = ["ecml"] }
egcpkg_dnd = "0.6.1"
```

> [!WARNING]
> 所有参与绘制的 crate 必须使用同一个 egui。如果编译器说需要一个 `egui::Ui`，却得到了另一个 `egui::Ui`，说明构建里有两个版本的 egui。用 `cargo tree -d` 可以看出第二个是谁带来的。

## 在 Rust 里使用

和 egui_component 的组件一样，在任意 egui `Ui` 里调用。绘制时使用你用 `egui_component::set_theme` 设置的主题。

```rust
use egcpkg_dnd::{draggable::Draggable, droppable::Droppable};

Draggable::new(Id::unique("report"), "report.pdf".to_owned())
    .show(ui, |ui| ui.add(Text::new("report.pdf")));

let trash = Droppable::new().show::<String, _>(ui, |ui| ui.add(Text::new("Trash")));
if let Some(file) = trash.dropped {
    state.delete(&file.payload);
}
```

如果你不用 ECML，可以关掉包的默认 feature，这样 ECML 相关的代码都不会被编译：

```sh
cargo add egcpkg_dnd --no-default-features
```

## 在 ECML 里使用

打开 egui_component 的 `ecml` feature，然后在 `View` 上注册这个包。用 derive 时写在 `#[view]` 里：

```rust
#[derive(ecml::Bind)]
#[view(package = egcpkg_dnd::package())]
struct State {
    /// What was dropped last.
    #[model]
    dropped: String,
}

#[ecml::bind]
impl State {
    #[on]
    fn delete(&mut self) {
        println!("Deleted {}", self.dropped);
    }
}

let view = ecml::View::<State>::derived().load(ecml::source!("ui/files.ecml"))?;
```

用 builder 也一样：

```rust
let view = ecml::View::<State>::builder()
    .package(egcpkg_dnd::package())
    .model("dropped", |s| s.dropped.clone(), |s, v| s.dropped = v)
    .on("delete", |s| s.delete())
    .load(ecml::source!("ui/files.ecml"))?;
```

之后模板就可以引入包里的文件。以 `./` 或 `../` 开头的是你自己的文件，其他的都以包名开头：

```ecml
import Draggable from "egcpkg_dnd/draggable.ecml"
import Droppable from "egcpkg_dnd/droppable.ecml"

<layout item_spacing.y="8.0">
    <Draggable payload="report.pdf"><text>report.pdf</text></Draggable>
    <Droppable :dropped="dropped" :on_drop="delete"><text>Trash</text></Droppable>
</layout>
```

## 需要什么就传什么

包里的文件看不到你注册的名字，只能看到你传入的 prop。上面的模板里，`Droppable` 会把 payload 写进 `dropped`，然后运行 `delete`，因为这两个都传给了它。

依赖其他包的包会自动带上它们。比如 `egcpkg_grid_layout` 使用了 `egcpkg_dnd`，你只需要注册前者。如果你自己也要引入 `egcpkg_dnd` 的文件，就把它也注册上。

<x-actions primary="查看示例" primary_href="example.md" secondary="创建包" secondary_href="create.md" />
