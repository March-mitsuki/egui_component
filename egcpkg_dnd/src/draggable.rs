//! Content the user can drag, carrying a payload to a [`droppable`](crate::droppable) or
//! [`sortable`](crate::sortable) of the same group.
use egui::{Id, Ui};
use egui_component::theme::Theme;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Opacity of the content while it follows the pointer. Its place in the layout
    /// stays empty until the drag ends.
    pub dragging_opacity: f32,
}
impl Style {
    pub fn new(_theme: &Theme) -> Self {
        Self {
            dragging_opacity: 0.8,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    /// Only areas of the same group accept the payload. Default `""`.
    pub group: &'a str,
    /// Draws the content without letting it be dragged. Inside a sortable it still
    /// counts as an item, so indices stay the list's.
    pub disabled: bool,
}
impl<'a> Options<'a> {
    pub fn group(mut self, group: &'a str) -> Self {
        self.group = group;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

pub struct Response<R> {
    pub inner: R,
    pub response: egui::Response,
    /// Whether the content is being dragged now.
    pub dragging: bool,
}

/// Draws `add_contents` so that it can be dragged. `id` identifies it across frames, like
/// egui's [`Ui::dnd_drag_source`]; give each item of a list its own, such as
/// `Id::unique(("card", card.id))`. Dropped on an area of `options.group` that takes `P`,
/// the area receives `payload`.
pub fn render<P, R>(
    ui: &mut Ui,
    id: Id,
    payload: P,
    style: Style,
    options: Options<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Response<R>
where
    P: Send + Sync + 'static,
{
    let dragging = !options.disabled && ui.ctx().is_being_dragged(id);
    let egui::InnerResponse { inner, response } = if options.disabled {
        ui.scope(add_contents)
    } else {
        let dragged = crate::Dragged {
            group: options.group.to_owned(),
            value: Arc::new(payload),
            source: id,
        };
        ui.dnd_drag_source(id, dragged, |ui| {
            if dragging {
                ui.multiply_opacity(style.dragging_opacity);
            }
            add_contents(ui)
        })
    };
    crate::sortable::report(ui.ctx(), options.group, id, response.rect);
    Response {
        inner,
        response,
        dragging,
    }
}
