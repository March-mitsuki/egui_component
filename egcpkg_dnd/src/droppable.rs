//! An area that receives a payload dropped on it from a [`draggable`](crate::draggable).
use egui::{CornerRadius, Margin, Stroke, Ui};
use std::sync::Arc;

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

/// What the builder passes to the drawing below.
#[derive(Clone, Copy, Debug, Default)]
struct Options<'a> {
    /// Accepts payloads of this group only. Default `""`.
    group: &'a str,
    /// Accepts nothing, and keeps the idle outline.
    disabled: bool,
}

/// What a [`Droppable`] did this frame.
pub struct DroppableResponse<P, R> {
    pub inner: R,
    pub response: egui::Response,
    /// Something it accepts is over it.
    pub hovered: bool,
    /// The payload dropped on it this frame.
    pub dropped: Option<Arc<P>>,
}

/// An outlined area, as wide as the space available, that accepts a `P` of its
/// [`group`](Self::group). The outline shows when such a payload is dragged and when it
/// is over the area. In a disabled `Ui`, as with `ui.add_enabled_ui(false, ..)`, it
/// accepts nothing and keeps the idle outline.
///
/// ```ignore
/// let r = Droppable::new().group("cards").show::<u64, _>(ui, |ui| ui.label("Done"));
/// if let Some(card) = r.dropped { done.push(*card); }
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
            .clone()
            .unwrap_or_else(|| DroppableStyle::builder().build(ui));
        let options = Options {
            group: &self.group,
            disabled: !ui.is_enabled(),
        };
        render(ui, style, options, add_contents)
    }
}

fn render<P, R>(
    ui: &mut Ui,
    style: DroppableStyle,
    options: Options<'_>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> DroppableResponse<P, R>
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
    DroppableResponse {
        inner,
        response,
        hovered,
        dropped,
    }
}
