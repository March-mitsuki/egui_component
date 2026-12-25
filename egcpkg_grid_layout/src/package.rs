//! The ECML package: `GridLayout`, `GridItem` and `GridHandle` over the Rust components.
use crate::{Compact, GridItem, GridLayout, Layout};
use egui::{Response, Ui};
use egui_component::ecml::{self, Cx, Package};
use std::any::Any;

/// The package, for [`Builder::package`](egui_component::ecml::Builder::package).
///
/// ```ignore
/// let view = View::<State>::builder()
///     .package(egcpkg_grid_layout::package())
///     .model("layout", |s| s.layout.clone(), |s, v| s.layout = v)
///     .load(ecml::source!("ui/dashboard.ecml"))?;
/// ```
///
/// ```html
/// import GridLayout from "egcpkg_grid_layout/grid_layout.ecml"
/// import GridItem from "egcpkg_grid_layout/grid_item.ecml"
/// import GridHandle from "egcpkg_grid_layout/grid_handle.ecml"
/// ```
///
/// - `<GridLayout :layout="..." :on_change="..." columns="12" row_height="40.0" gap="8.0"
///   compact disabled>`: `layout` is a `&mut String`, the JSON of a [`Layout`]. It is
///   written when the user lets go of an item in a new place, then `on_change` runs.
/// - `<GridItem item="..." movable resizable disabled>`: a panel, by its key. `default_w`
///   and `default_h` are its size when the layout does not know it; `min_w`, `min_h`,
///   `max_w` and `max_h` limit it, a maximum of 0 being none.
/// - `<GridHandle>`: inside a GridItem, only its content starts a drag.
pub fn package<S: 'static>() -> Package<S> {
    Grid::package()
}

struct Grid;

#[ecml::widgets(dir = "ecml", depends = egcpkg_dnd::package())]
impl Grid {
    #[widget(slots("default"), handlers(on_change: Option<fn()>))]
    fn grid_layout(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>,
        #[model] layout: String,
        columns: i32,
        row_height: f32,
        gap: f32,
        compact: bool,
    ) -> Response {
        // Text that is no layout holds no places to keep.
        let mut layout = Layout::from_json(&layout).unwrap_or_default();
        let r = GridLayout::new(cx.id(), &mut layout)
            .columns(size(columns))
            .row_height(row_height)
            .gap(egui::Vec2::splat(gap))
            .compact(if compact {
                Compact::Vertical
            } else {
                Compact::None
            })
            .show(ui, |ui| cx.slot("default", ui));
        if r.changed {
            cx.set("layout", layout.to_json());
            cx.call("on_change");
        }
        r.response
    }

    #[widget(slots("default"))]
    fn grid_item(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>,
        item: String,
        default_w: i32,
        default_h: i32,
        min_w: i32,
        min_h: i32,
        max_w: i32,
        max_h: i32,
        movable: bool,
        resizable: bool,
    ) -> Response {
        let max = |cells| match cells {
            ..=0 => u32::MAX,
            max => size(max),
        };
        GridItem::new(item)
            .default_size(size(default_w), size(default_h))
            .min_size(size(min_w), size(min_h))
            .max_size(max(max_w), max(max_h))
            .movable(movable)
            .resizable(resizable)
            .show(ui, |ui| cx.slot("default", ui))
            .response
    }
}

/// A number of cells, at least 1.
fn size(cells: i32) -> u32 {
    u32::try_from(cells).unwrap_or(1).max(1)
}
