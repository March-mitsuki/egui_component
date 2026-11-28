# egui_component_style_macros

Internal procedural macros for [`egui_component`](https://github.com/March-mitsuki/egui_component). This crate is not meant to be used on its own: depend on `egui_component`, which re-exports what you need.

Despite the name, it is no longer only about styling. It currently provides:

- `#[derive(FrameModifier)]`: generates the `fill`, `stroke`, `inner_margin`, `outer_margin`, `corner_radius` and `shadow` builder methods shared by components.
- `ecml::source!("path")`: locates an ECML file and everything it imports, and embeds them with `include_str!` when hot reloading is not available. Use it through `egui_component::ecml::source!` (requires the `ecml` feature).

The crate keeps its original name to avoid a rename on crates.io. Its API follows `egui_component` and may change in any release.

---

[`egui_component`](https://github.com/March-mitsuki/egui_component) 内部使用的过程宏库，不应单独使用：请依赖 `egui_component`，需要的内容都由它重新导出。

虽然名字里有 style，它已经不只服务于样式，目前提供：

- `#[derive(FrameModifier)]`：为组件生成共用的 `fill`、`stroke`、`inner_margin`、`outer_margin`、`corner_radius` 和 `shadow` 构建方法。
- `ecml::source!("path")`：定位 ECML 文件及其引入的所有文件，在无法热更新时用 `include_str!` 嵌入。请通过 `egui_component::ecml::source!` 使用（需要开启 `ecml` feature）。

为避免在 crates.io 上改名，库名保持不变。它的 API 跟随 `egui_component`，任何版本都可能变化。
