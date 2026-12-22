---
title: 快速开始
description: 在 eframe 应用里用上 ECML：一个模板、它读取的状态，以及一次绘制调用。
---

在一个新的 eframe 项目中使用 ECML：添加依赖、编写模板、注册状态，然后显示它。本指南中的每个 demo 都可以直接编辑，输入后立即重新渲染。

## 安装

启用 `egui_component` 的 `ecml` feature。ECML 可以画进任意 egui `Ui`，不依赖 eframe；本指南用 eframe 作为宿主。`theme.json` 可以从仓库的 `examples` 目录复制，也可以用[主题生成器](../theme-generator)创建。

```bash
cargo add egui_component --features ecml
cargo add eframe egui
```

## 编写模板

在 `Cargo.toml` 旁边创建 `ui/counter.ecml`。模板只有一个根节点。双花括号（见下方模板）插入一个值，`e-model` 把输入控件绑定到可编辑的值，`@click` 调用 handler。可编辑控件应设置 `id`，这样修改模板后焦点和光标仍能保留。

```ecml
<!-- ui/counter.ecml -->
<layout item_spacing.y="8.0">
    <text size="heading">Hello, {{ name }}</text>
    <text_edit id="name" e-model="name" hint_text="Your name" />
    <layout main_dir="left_to_right" item_spacing.x="8.0" cross_align="center">
        <button id="increment" @click="increment">Increment</button>
        <text>{{ count }}</text>
    </layout>
</layout>
```

## 注册状态并加载 View

状态由 Rust 持有。用 `#[model]` 标注模板可以读写的字段，用 `#[bind]` 标注只读的字段；`#[ecml::bind]` 块里用 `#[on]` 标注的方法是 handler。`derived` 注册它们，模板不能使用其他任何东西。`source!` 相对于 `Cargo.toml` 解析路径：原生 debug 构建读取文件，并在保存后重新加载；release 和 WASM 构建会把它嵌入程序。

`load` 会对照注册内容检查模板，出错时返回带文件、行和列的错误。

```rust
use egui_component::ecml;

#[derive(Default, ecml::Bind)]
struct State {
    #[model]
    name: String,
    #[bind]
    count: i64,
}

#[ecml::bind]
impl State {
    #[on]
    fn increment(&mut self) {
        self.count += 1;
    }
}

let view = ecml::View::<State>::builder()
    .derived()
    .load(ecml::source!("ui/counter.ecml"))?;
```

## 显示

`View` 和状态应保存在应用中，不要每帧重新创建；每个 pass 用一个 `Ui` 和状态调用一次 `show`。主题和其他组件一样，用 `egui_component::set_theme` 设置一次。用 `cargo` `run` 运行应用，然后编辑 `ui/counter.ecml` 并保存：窗口无需重启就会更新，输入的名字和计数也会保留。修改 Rust 代码或注册内容仍需重新编译。

```rust
use egui_component::{ecml, theme::UiTheme};

struct App {
    state: State,
    view: ecml::View<State>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            self.view.show(ui, &mut self.state);
        });
    }
}

fn main() -> eframe::Result {
    let app = App {
        state: State::default(),
        view, // built as above
    };
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();
    eframe::run_native(
        "My app",
        Default::default(),
        Box::new(|cc| {
            egui_component::set_theme(&cc.egui_ctx, ui_theme);
            Ok(Box::new(app))
        }),
    )
}
```

## 试一试

这些页面上的每个示例都可以编辑：修改预览下方的模板，预览会随输入更新。

<x-ecml of="counter" />
