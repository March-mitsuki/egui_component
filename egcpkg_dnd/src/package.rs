//! The ECML package: `Draggable`, `Droppable`, `Sortable` and `SortableItem` over the Rust modules, with
//! `String` payloads.
use crate::{draggable, droppable, sortable};
use egui::{Response, Ui};
use egui_component::ecml::{self, Cx, Package};
use std::any::Any;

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
/// import SortableItem from "egcpkg_dnd/sortable_item.ecml"
/// ```
///
/// `disabled` on any of them works as egui's `add_enabled_ui(false, ..)`.
///
/// - `<Draggable payload="..." group="" disabled>`: its content can be dragged, carrying
///   the String `payload`.
/// - `<DragHandle>`: inside a Draggable or SortableItem, only its content starts a drag,
///   so the rest may hold other Draggables.
/// - `<Droppable :dropped="..." :on_drop="..." group="" disabled>`: a drop writes the
///   payload to the `&mut String` `dropped`, then runs the `fn()` `on_drop`.
/// - `<Sortable :dropped="..." :index="..." :on_drop="..." group="" frame disabled>`:
///   its SortableItems of the same group are its items. It is framed and outlined like a
///   Droppable unless `frame` is false. A drop writes the payload to `dropped`
///   and where it goes to the `&mut i32` `index` (counted without the item, as
///   [`sortable::Move::index`]), then runs `on_drop`.
/// - `<SortableItem payload="..." group="" disabled>`: a Draggable that the Sortable around
///   it makes room for.
pub fn package<S: 'static>() -> Package<S> {
    Dnd::package()
}

struct Dnd;

#[ecml::widgets(dir = "ecml")]
impl Dnd {
    #[widget(slots("default"))]
    fn draggable(ui: &mut Ui, cx: &mut Cx<impl Any>, payload: String, group: String) -> Response {
        draggable::Draggable::new(cx.id(), payload)
            .group(group)
            .show(ui, |ui| cx.slot("default", ui))
            .response
    }

    #[widget(slots("default"))]
    fn drag_handle(ui: &mut Ui, cx: &mut Cx<impl Any>) -> Response {
        draggable::handle(ui, |ui| cx.slot("default", ui)).response
    }

    #[widget(slots("default"), handlers(on_drop: fn()))]
    fn droppable(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>,
        #[model] _dropped: String,
        group: String,
    ) -> Response {
        let r = droppable::Droppable::new()
            .group(group)
            .show::<String, _>(ui, |ui| cx.slot("default", ui));
        if let Some(dropped) = r.dropped {
            cx.set("dropped", (*dropped.payload).clone());
            cx.call("on_drop");
        }
        r.response
    }

    #[widget(slots("default"))]
    fn sortable_item(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>,
        payload: String,
        group: String,
    ) -> Response {
        sortable::SortableItem::new(cx.id(), payload)
            .group(group)
            .show(ui, |ui| cx.slot("default", ui))
            .response
    }

    #[widget(slots("default"), handlers(on_drop: fn()))]
    fn sortable(
        ui: &mut Ui,
        cx: &mut Cx<impl Any>,
        #[model] _dropped: String,
        #[model] _index: i32,
        group: String,
        frame: bool,
    ) -> Response {
        let style = sortable::SortableStyle::builder().framed(frame).build(ui);
        let r = sortable::Sortable::new(cx.id())
            .group(group)
            .style(style)
            .show::<String, _>(ui, |ui| cx.slot("default", ui));
        if let Some(moved) = r.moved {
            cx.set("dropped", (*moved.payload).clone());
            cx.set("index", i32::try_from(moved.index).unwrap_or(i32::MAX));
            cx.call("on_drop");
        }
        r.response
    }
}
