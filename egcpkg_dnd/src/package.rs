//! The ECML package: `Draggable`, `Droppable` and `Sortable` over the Rust modules, with
//! `String` payloads.
use crate::{draggable, droppable, sortable};
use egui_component::ecml::{self, Cx, Package};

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
                    let (style, group, disabled) = common(ui, cx, draggable::Style::new);
                    let options = draggable::Options::default()
                        .group(&group)
                        .disabled(disabled);
                    let payload = cx.prop::<String>("payload");
                    draggable::render(ui, cx.id(), payload, style, options, |ui| {
                        cx.slot("default", ui)
                    })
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
                    let (style, group, disabled) = common(ui, cx, droppable::Style::new);
                    let options = droppable::Options::default()
                        .group(&group)
                        .disabled(disabled);
                    let r = droppable::render::<String, _>(ui, style, options, |ui| {
                        cx.slot("default", ui)
                    });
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
                    let style = if cx.prop::<bool>("frame") {
                        sortable::Style::new
                    } else {
                        sortable::Style::new_no_frame
                    };
                    let (style, group, disabled) = common(ui, cx, style);
                    let options = sortable::Options::default()
                        .group(&group)
                        .disabled(disabled);
                    let r = sortable::render::<String, _>(ui, cx.id(), style, options, |ui| {
                        cx.slot("default", ui)
                    });
                    if let Some(moved) = r.moved {
                        cx.set("dropped", (*moved.payload).clone());
                        cx.set("index", i32::try_from(moved.index).unwrap_or(i32::MAX));
                        cx.call("on_drop");
                    }
                    r.response
                })
        })
}

/// The style from the theme, the `group` prop every component takes, and whether it is
/// disabled: `disabled` on an `x-` tag disables the whole widget, as egui's
/// `add_enabled_ui` does.
fn common<S: 'static, T>(
    ui: &egui::Ui,
    cx: &Cx<'_, S>,
    style: impl FnOnce(&egui_component::theme::Theme) -> T,
) -> (T, String, bool) {
    (
        style(cx.theme()),
        cx.prop::<String>("group"),
        !ui.is_enabled(),
    )
}
