---
title: 示例
description: 用 egui_component、三个包和 egui_plot 拼成一个仪表盘，共享同一份状态。
---

这个仪表盘由五个 crate 组成。它们共享同一份状态，所以在一处操作，其他地方也会跟着变：

- 把 **Memory** 拖到图表上，它的曲线就会出现。
- 拨动开关，显示或隐藏一条曲线。
- 在聊天里输入 `show network`。
- 拖动标题移动面板，拉右下角调整大小。

<x-package of="mix" />

## 每个 crate 负责什么

| Crate | 负责的部分 |
| --- | --- |
| `egui_component` | 卡片、开关、徽标、时间范围和所有文字 |
| `egcpkg_grid_layout` | 可以移动和调整大小的面板 |
| `egcpkg_dnd` | 把指标拖到图表上 |
| `egcpkg_message_scroll` | 聊天 |
| [`egui_plot`](https://github.com/emilk/egui_plot) | 图表。它不是我们的包 |

它们互相都不认识。每个 crate 只在拿到的 `Ui` 里绘制，并告诉你发生了什么，由 `State` 把它们连起来。

## 和其他 egui 库混用

任何在 egui `Ui` 里绘制的库都可以这样用，桌面和 Web 都行。需要注意两点：

- **只用一个版本的 egui。** 选择与你的 egui 对应的版本。对 egui 0.37 来说，就是 egui_plot 0.38。
- **第三方库的颜色可能要单独设置。** egui_component 是非侵入式的，`set_theme` 只管我们自己组件的主题。其他库的颜色要按那个库的约定来设置，例如上面的 `plot` 函数就把主题里的颜色传给了 egui_plot。

## 用 ECML 写

在模板里，egui_plot 变成一个标签：`<x-plot>` 是一个 [Rust 控件](../ecml/rust-widgets.md)，调用的就是上面的 `plot` 函数。编辑模板，试试重新安排这些面板：

<x-ecml of="mix" />

状态里注册了三个包和这个控件：

```rust
#[derive(ecml::Bind)]
#[view(
    package = egcpkg_dnd::package(),
    package = egcpkg_grid_layout::package(),
    package = egcpkg_message_scroll::package()
)]
struct State { /* ... */ }

#[ecml::bind]
impl State {
    #[widget("plot")]
    fn chart(ui: &mut Ui, cx: &mut ecml::Cx<Self>) -> Response {
        let state = cx.state();
        plot(ui, &state.shown(), state.minutes())
    }
}
```
