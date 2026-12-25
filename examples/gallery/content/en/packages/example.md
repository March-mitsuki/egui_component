---
title: Example
description: One dashboard from egui_component, three packages and egui_plot, all sharing one state.
---

This dashboard is made from five crates. They share one state, so an action in one part shows up in the others:

- Drag **Memory** onto the chart, and its line appears.
- Flip a switch to show or hide a line.
- Write `show network` in the chat.
- Drag a panel by its title, or resize it by its bottom right corner.

<x-package of="mix" />

## What each crate does

| Crate | Part |
| --- | --- |
| `egui_component` | Cards, switches, badges, the time range and all text |
| `egcpkg_grid_layout` | Panels that move and resize |
| `egcpkg_dnd` | Dragging a metric onto the chart |
| `egcpkg_message_scroll` | The chat |
| [`egui_plot`](https://github.com/emilk/egui_plot) | The chart. It is not one of our packages |

None of them knows about the others. Each draws into the `Ui` it is given and reports what happened, and `State` connects them.

## Use other egui libraries

Any library that draws into an egui `Ui` can be used in this way, on the desktop and on the web. Mind two things:

- **Use one version of egui.** Pick the release of the library made for your egui. For egui 0.37, that is egui_plot 0.38.
- **Other libraries may need their colors set separately.** egui_component is non-intrusive, so `set_theme` only themes our own components. Set the colors of another library in the way it expects. The `plot` function above, for example, passes colors from the theme to egui_plot.

## The same in ECML

In a template, egui_plot becomes a tag. `<x-plot>` is a [Rust widget](../ecml/rust-widgets.md) that calls the same `plot` function. Edit the template to rearrange the panels:

<x-ecml of="mix" />

The state registers the three packages and the widget:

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
