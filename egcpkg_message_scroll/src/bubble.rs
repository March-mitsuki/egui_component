//! A framed message body, as wide as its content up to a share of the room, with
//! reactions hanging on its bottom edge.
//!
//! It does not place itself: in a [`message`](crate::message) it sits on the side the
//! message gives it. [`Bubble::mine`] only picks its colors and the side its reactions
//! hang on, so pass the message's own.
use egui::{Color32, CornerRadius, Frame, Margin, Rect, Stroke, Ui, Vec2, pos2, vec2};

/// The parts [`Bubble::show`] asks its drawing function for, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Inside the frame.
    Content,
    /// On the frame's bottom edge, from its inner corner: the left one for others'
    /// messages, the right one for [`Bubble::mine`]. Takes no room when empty.
    Reaction,
}

/// How a [`Bubble`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct BubbleStyle {
    pub fill: Color32,
    pub stroke: Stroke,
    /// The colors of [`Bubble::mine`].
    pub mine_fill: Color32,
    pub mine_stroke: Stroke,
    pub corner_radius: CornerRadius,
    pub inner_margin: Margin,
    /// The widest it gets, as a share of the room it is given.
    pub max_width: f32,
    /// How far the reactions reach up over the frame's bottom edge.
    pub reaction_overlap: f32,
    /// How far in from the frame's corner the reactions start.
    pub reaction_inset: f32,
}
impl BubbleStyle {
    /// Starts a [`BubbleStyleBuilder`]; its `build(ui)` gives the theme's `BubbleStyle`, light or dark as `ui` is.
    pub fn builder() -> BubbleStyleBuilder {
        BubbleStyleBuilder::default()
    }
}

/// From the theme `ui` draws with.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct BubbleStyleBuilder {}

impl BubbleStyleBuilder {
    /// The `BubbleStyle` from the theme set with `egui_component::set_theme`, light or dark as `ui` is.
    pub fn build(self, ui: &Ui) -> BubbleStyle {
        let theme = egui_component::theme::current(ui);
        BubbleStyle {
            fill: theme.colors.bg.subtle,
            stroke: Stroke::new(1.0, theme.colors.bg.accent),
            mine_fill: theme.colors.bg.accent,
            mine_stroke: Stroke::NONE,
            corner_radius: CornerRadius::same((theme.corner_radius.xl * 1.25) as u8),
            inner_margin: Margin::symmetric(16, 10),
            max_width: 0.8,
            reaction_overlap: 6.0,
            reaction_inset: 12.0,
        }
    }
}

/// A framed message body with reactions on its edge.
///
/// ```ignore
/// Bubble::new("hello").mine(true).show(ui, |ui, part| match part {
///     Part::Content => { ui.label("Hello"); }
///     Part::Reaction => {}
/// });
/// ```
pub struct Bubble {
    id_salt: egui::IdSalt,
    mine: bool,
    style: Option<BubbleStyle>,
}
impl Bubble {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: egui::IdSalt::new(("egcpkg_bubble", id_salt)),
            mine: false,
            style: None,
        }
    }
    /// The user's own message: its colors, and reactions on the right corner.
    pub fn mine(mut self, mine: bool) -> Self {
        self.mine = mine;
        self
    }
    /// The look; from the theme when not set.
    pub fn style(mut self, style: BubbleStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Draws the bubble at the top left of `ui`; `draw` is called for each [`Part`].
    pub fn show(self, ui: &mut Ui, mut draw: impl FnMut(&mut Ui, Part)) -> egui::Response {
        let id = ui.make_persistent_id(self.id_salt);
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| BubbleStyle::builder().build(ui));
        let (fill, stroke) = if self.mine {
            (style.mine_fill, style.mine_stroke)
        } else {
            (style.fill, style.stroke)
        };
        let room = ui.available_width();
        let inner =
            (room * style.max_width - style.inner_margin.sum().x - 2.0 * stroke.width).max(0.0);
        let frame = Frame::new()
            .fill(fill)
            .stroke(stroke)
            .corner_radius(style.corner_radius)
            .inner_margin(style.inner_margin)
            .show(ui, |ui| {
                ui.set_max_width(inner);
                draw(ui, Part::Content);
            })
            .response;
        let edge = frame.rect;
        let max = vec2(room, f32::INFINITY);
        let top = edge.bottom() - style.reaction_overlap;
        let (reaction, ()) = if self.mine {
            crate::placed(
                ui,
                id.with("reaction"),
                max,
                |size| pos2(edge.right() - style.reaction_inset - size.x, top),
                |ui| draw(ui, Part::Reaction),
            )
        } else {
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(id.with("reaction"))
                    .max_rect(Rect::from_min_size(
                        pos2(edge.left() + style.reaction_inset, top),
                        max,
                    ))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            draw(&mut child, Part::Reaction);
            let drawn = child.min_rect();
            (
                if drawn.is_positive() {
                    drawn
                } else {
                    Rect::from_min_size(drawn.min, Vec2::ZERO)
                },
                (),
            )
        };
        let mut rect = edge;
        if reaction.is_positive() {
            rect = rect.union(reaction);
            ui.advance_cursor_after_rect(reaction);
        }
        ui.interact(rect, id, egui::Sense::hover())
    }
}
