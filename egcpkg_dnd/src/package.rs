//! The ECML package: `Draggable`, `Droppable` and `Sortable` over the Rust modules, with
//! `String` payloads.
use crate::{draggable, droppable, sortable};
use egui_component::ecml::{self, Package};

/// The package, for [`Builder::package`](egui_component::ecml::Builder::package).
///
/// ```ignore
/// let view = View::<State>::builder()
///     .package(egcpkg_dnd::package())
///     .load(ecml::source!("ui/board.ecml"))?;
/// ```
///
/// ```html
/// import Draggable from "egcpkg_dnd/draggable.ecml"
/// import DragHandle from "egcpkg_dnd/drag_handle.ecml"
/// import Droppable from "egcpkg_dnd/droppable.ecml"
/// import Sortable from "egcpkg_dnd/sortable.ecml"
/// ```
///
/// `disabled` on any of them works as egui's `add_enabled_ui(false, ..)`.
///
/// - `<Draggable payload="..." group="" disabled>`: its content can be dragged, carrying
///   the String `payload`.
/// - `<DragHandle>`: inside a Draggable, only its content starts a drag, so the rest
///   of the Draggable may hold other Draggables.
/// - `<Droppable :dropped="..." :on_drop="..." group="" disabled>`: a drop writes the
///   payload to the `&mut String` `dropped`, then runs the `fn()` `on_drop`.
/// - `<Sortable :dropped="..." :index="..." :on_drop="..." group="" frame disabled>`:
///   its Draggables of the same group are its items. It is framed and outlined like a
///   Droppable unless `frame` is false. A drop writes the payload to `dropped`
///   and where it goes to the `&mut i32` `index` (counted without the item, as
///   [`sortable::Move::index`]), then runs `on_drop`.
pub fn package<S: 'static>() -> Package<S> {
    ecml::package!("ecml")
        .widget("draggable", |w| {
            w.prop::<String>("payload")
                .prop::<String>("group")
                .slots(["default"])
                .show(|ui, cx| {
                    draggable::Draggable::new(cx.id(), cx.prop::<String>("payload"))
                        .group(cx.prop::<String>("group"))
                        .show(ui, |ui| cx.slot("default", ui))
                        .response
                })
        })
        .widget("drag_handle", |w| {
            w.slots(["default"])
                .show(|ui, cx| draggable::handle(ui, |ui| cx.slot("default", ui)).response)
        })
        .widget("droppable", |w| {
            w.model::<String>("dropped")
                .handler::<fn()>("on_drop")
                .prop::<String>("group")
                .slots(["default"])
                .show(|ui, cx| {
                    let r = droppable::Droppable::new()
                        .group(cx.prop::<String>("group"))
                        .show::<String, _>(ui, |ui| cx.slot("default", ui));
                    if let Some(payload) = r.dropped {
                        cx.set("dropped", (*payload).clone());
                        cx.call("on_drop");
                    }
                    r.response
                })
        })
        .widget("sortable", |w| {
            w.model::<String>("dropped")
                .model::<i32>("index")
                .handler::<fn()>("on_drop")
                .prop::<String>("group")
                .prop::<bool>("frame")
                .slots(["default"])
                .show(|ui, cx| {
                    let style = sortable::SortableStyle::builder()
                        .framed(cx.prop::<bool>("frame"))
                        .build(ui);
                    let r = sortable::Sortable::new(cx.id())
                        .group(cx.prop::<String>("group"))
                        .style(style)
                        .show::<String, _>(ui, |ui| cx.slot("default", ui));
                    if let Some(moved) = r.moved {
                        cx.set("dropped", (*moved.payload).clone());
                        cx.set("index", i32::try_from(moved.index).unwrap_or(i32::MAX));
                        cx.call("on_drop");
                    }
                    r.response
                })
        })
}
