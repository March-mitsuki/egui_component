//! An area that receives a payload dropped on it from a [`draggable`](crate::draggable).
use egui::{CornerRadius, Margin, Stroke, Ui};
use egui_component::theme::Theme;
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub inner_margin: Margin,
    pub corner_radius: CornerRadius,
    /// The outline while nothing it accepts is dragged.
    pub stroke: Stroke,
    /// The outline while something it accepts is dragged elsewhere.
    pub active_stroke: Stroke,
    /// The outline while something it accepts is over it.
    pub hover_stroke: Stroke,
}
impl Style {
    pub fn new(theme: &Theme) -> Self {
        let accent = theme.colors.primary.normal();
        Self {
            inner_margin: Margin::same(8),
            corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
            stroke: Stroke::new(1.0, theme.colors.gray.border()),
            active_stroke: Stroke::new(1.0, accent),
            hover_stroke: Stroke::new(2.0, accent),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    /// Accepts payloads of this group only. Default `""`.
    pub group: &'a str,
    /// Accepts nothing, and keeps the idle outline.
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

pub struct Response<P, R> {
    pub inner: R,
    pub response: egui::Response,
    /// Something it accepts is over it.
    pub hovered: bool,
    /// The payload dropped on it this frame.
    pub dropped: Option<Arc<P>>,
}

/// Draws `add_contents` in an outlined area, as wide as the space available, that accepts
/// a `P` of `options.group`. The outline shows when such a payload is dragged and when it
/// is over the area.
pub fn render<P, R>(
    ui: &mut Ui,
    style: Style,
    options: Options<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Response<P, R>
where
    P: Send + Sync + 'static,
{
    let egui::InnerResponse { inner, response } = egui::Frame::new()
        .inner_margin(style.inner_margin)
        .corner_radius(style.corner_radius)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            add_contents(ui)
        });
    let dragged = (!options.disabled)
        .then(|| crate::Dragged::<P>::current(ui.ctx(), options.group))
        .flatten();
    let hovered = dragged.is_some() && response.contains_pointer();
    let stroke = match (&dragged, hovered) {
        (_, true) => style.hover_stroke,
        (Some(_), false) => style.active_stroke,
        (None, false) => style.stroke,
    };
    ui.painter().rect_stroke(
        response.rect,
        style.corner_radius,
        stroke,
        egui::StrokeKind::Inside,
    );
    let dropped = dragged
        .filter(|_| hovered && crate::released(ui.ctx()))
        .map(|dragged| dragged.value.clone());
    Response {
        inner,
        response,
        hovered,
        dropped,
    }
}
