//! Drag and drop for ECML templates, as an `egui_component` package.
//!
//! Register it on the View, then import its components:
//!
//! ```ignore
//! let view = View::<State>::builder()
//!     .package(egcpkg_dnd::package())
//!     .load(ecml::source!("ui/board.ecml"))?;
//! ```
//!
//! ```html
//! import Draggable from "egcpkg_dnd/draggable.ecml"
//! import DropZone from "egcpkg_dnd/drop_zone.ecml"
//! <DropZone :dropped="dropped" :on_drop="column.drop">
//!     <Draggable e-for="card in column.cards" :payload="card.id">...</Draggable>
//! </DropZone>
//! ```
//!
//! - `<Draggable payload="...">`: its content can be dragged, carrying `payload`.
//! - `<DropZone :dropped="..." :on_drop="...">`: a drop writes the payload to the
//!   `&mut String` `dropped`, then runs the `fn()` `on_drop`, where the application moves
//!   its data.
use egui_component::ecml::{self, Package};

/// What a `<Draggable>` carries. A type of its own, so drop zones ignore other payloads.
struct Payload(String);

/// The package, for [`Builder::package`](egui_component::ecml::Builder::package).
pub fn package<S: 'static>() -> Package<S> {
    ecml::package!("ecml")
        .widget("drag_source", |w| {
            w.prop::<String>("payload")
                .slots(["default"])
                .show(|ui, cx| {
                    let payload = cx.prop::<String>("payload");
                    let id = ui.make_persistent_id(("egcpkg_dnd", &payload));
                    ui.dnd_drag_source(id, Payload(payload), |ui| cx.slot("default", ui))
                        .response
                })
        })
        .widget("drop_zone", |w| {
            w.model::<String>("dropped")
                .handler("on_drop")
                .slots(["default"])
                .show(|ui, cx| {
                    let theme = cx.theme();
                    let radius = theme.corner_radius.md;
                    let idle = theme.colors.gray.border();
                    let accent = theme.colors.primary.normal();
                    let carrying = egui::DragAndDrop::has_payload_of_type::<Payload>(ui.ctx());
                    let response = egui::Frame::new()
                        .inner_margin(8.0)
                        .corner_radius(radius)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            cx.slot("default", ui);
                        })
                        .response;
                    let over = carrying && response.contains_pointer();
                    let stroke = match (carrying, over) {
                        (_, true) => egui::Stroke::new(2.0, accent),
                        (true, false) => egui::Stroke::new(1.0, accent),
                        (false, false) => egui::Stroke::new(1.0, idle),
                    };
                    ui.painter().rect_stroke(
                        response.rect,
                        radius,
                        stroke,
                        egui::StrokeKind::Inside,
                    );
                    if let Some(payload) = response.dnd_release_payload::<Payload>() {
                        cx.set("dropped", payload.0.clone());
                        cx.call("on_drop");
                    }
                    response
                })
        })
}
