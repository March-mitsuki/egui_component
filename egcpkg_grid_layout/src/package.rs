//! The ECML package: `GridLayout`, `GridItem` and `GridHandle` over the Rust components.
use crate::{Compact, GridItem, GridLayout, Layout};
use egui_component::ecml::{self, Package};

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
    ecml::package!("ecml")
        .depends(egcpkg_dnd::package())
        .widget("grid_layout", |w| {
            w.model::<String>("layout")
                .handler::<Option<fn()>>("on_change")
                .prop::<i32>("columns")
                .prop::<f32>("row_height")
                .prop::<f32>("gap")
                .prop::<bool>("compact")
                .slots(["default"])
                .show(|ui, cx| {
                    // Text that is no layout holds no places to keep.
                    let mut layout =
                        Layout::from_json(&cx.prop::<String>("layout")).unwrap_or_default();
                    let r = GridLayout::new(cx.id(), &mut layout)
                        .columns(size(cx.prop("columns")))
                        .row_height(cx.prop("row_height"))
                        .gap(egui::Vec2::splat(cx.prop("gap")))
                        .compact(if cx.prop("compact") {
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
                })
        })
        .widget("grid_item", |w| {
            w.prop::<String>("item")
                .prop::<i32>("default_w")
                .prop::<i32>("default_h")
                .prop::<i32>("min_w")
                .prop::<i32>("min_h")
                .prop::<i32>("max_w")
                .prop::<i32>("max_h")
                .prop::<bool>("movable")
                .prop::<bool>("resizable")
                .slots(["default"])
                .show(|ui, cx| {
                    let max = |name| match cx.prop::<i32>(name) {
                        ..=0 => u32::MAX,
                        max => size(max),
                    };
                    GridItem::new(cx.prop::<String>("item"))
                        .default_size(size(cx.prop("default_w")), size(cx.prop("default_h")))
                        .min_size(size(cx.prop("min_w")), size(cx.prop("min_h")))
                        .max_size(max("max_w"), max("max_h"))
                        .movable(cx.prop("movable"))
                        .resizable(cx.prop("resizable"))
                        .show(ui, |ui| cx.slot("default", ui))
                        .response
                })
        })
}

/// A number of cells, at least 1.
fn size(cells: i32) -> u32 {
    u32::try_from(cells).unwrap_or(1).max(1)
}
