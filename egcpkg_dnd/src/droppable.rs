//! An area that receives a payload dropped on it from a [`draggable`](crate::draggable).
use egui::{CornerRadius, Margin, Stroke, Ui};

use crate::drag::{DropTarget, Over};

/// How a [`Droppable`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct DroppableStyle {
    pub inner_margin: Margin,
    pub corner_radius: CornerRadius,
    /// The outline while nothing it accepts is dragged.
    pub stroke: Stroke,
    /// The outline while something it accepts is dragged elsewhere.
    pub active_stroke: Stroke,
    /// The outline while something it accepts is over it.
    pub hover_stroke: Stroke,
}
impl DroppableStyle {
    /// Starts a [`DroppableStyleBuilder`]; its `build(ui)` gives the theme's `DroppableStyle`, light or dark as `ui` is.
    pub fn builder() -> DroppableStyleBuilder {
        DroppableStyleBuilder::default()
    }
}

/// From the theme `ui` draws with: outlined in the primary color while something it
/// accepts is dragged.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct DroppableStyleBuilder {}

impl DroppableStyleBuilder {
    /// The `DroppableStyle` from the theme set with `egui_component::set_theme`, light or dark as `ui` is.
    pub fn build(self, ui: &Ui) -> DroppableStyle {
        let theme = egui_component::theme::current(ui);
        let accent = theme.colors.primary.normal();
        DroppableStyle {
            inner_margin: Margin::same(8),
            corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
            stroke: Stroke::new(1.0, theme.colors.gray.border()),
            active_stroke: Stroke::new(1.0, accent),
            hover_stroke: Stroke::new(2.0, accent),
        }
    }
}

/// What a [`Droppable`] did this frame.
pub struct DroppableResponse<P, R> {
    pub inner: R,
    pub response: egui::Response,
    /// Something it accepts is being dragged, here or elsewhere.
    pub active: bool,
    /// What it accepts and is over it, the frame it is dropped in included.
    pub over: Option<Over<P>>,
    /// What was dropped on it this frame.
    pub dropped: Option<Over<P>>,
}

/// An outlined area, as wide as the space available, that accepts a `P` of its
/// [`group`](Self::group). The outline shows when such a payload is dragged and when it
/// is over the area. In a disabled `Ui`, as with `ui.add_enabled_ui(false, ..)`, it
/// accepts nothing and keeps the idle outline. For an area that looks different, use a
/// [`DropTarget`].
///
/// ```ignore
/// let r = Droppable::new().group("cards").show::<u64, _>(ui, |ui| ui.add(Text::new("Done")));
/// if let Some(card) = r.dropped { done.push(*card.payload); }
/// ```
#[derive(Default)]
pub struct Droppable {
    group: String,
    style: Option<DroppableStyle>,
}
impl Droppable {
    pub fn new() -> Self {
        Self::default()
    }
    /// Accepts payloads of this group only. Default `""`.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }
    /// The look; from the theme when not set.
    pub fn style(mut self, style: DroppableStyle) -> Self {
        self.style = Some(style);
        self
    }
    pub fn show<P, R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> DroppableResponse<P, R>
    where
        P: Send + Sync + 'static,
    {
        let style = self
            .style
            .unwrap_or_else(|| DroppableStyle::builder().build(ui));
        let egui::InnerResponse { inner, response } = egui::Frame::new()
            .inner_margin(style.inner_margin)
            .corner_radius(style.corner_radius)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                add_contents(ui)
            });
        let target = DropTarget::new(response.id)
            .group(self.group)
            .show::<P>(ui, response.rect);
        let stroke = match (target.active, &target.over) {
            (_, Some(_)) => style.hover_stroke,
            (true, None) => style.active_stroke,
            (false, None) => style.stroke,
        };
        ui.painter().rect_stroke(
            response.rect,
            style.corner_radius,
            stroke,
            egui::StrokeKind::Inside,
        );
        DroppableResponse {
            inner,
            response,
            active: target.active,
            over: target.over,
            dropped: target.dropped,
        }
    }
}
