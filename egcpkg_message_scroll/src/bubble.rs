//! A framed message body, as wide as its content up to a share of the room, with
//! reactions hanging on its bottom edge.
//!
//! It does not place itself: in a [`message`](crate::message) it sits on the side the
//! message gives it. [`Options::mine`] only picks its colors and the side its reactions
//! hang on, so pass the message's own.
use egui::{Color32, CornerRadius, Frame, Margin, Rect, Stroke, Ui, Vec2, pos2, vec2};
use egui_component::theme::Theme;

/// The parts [`render`] asks its drawing function for, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Inside the frame.
    Content,
    /// On the frame's bottom edge, from its inner corner: the left one for others'
    /// messages, the right one for [`Options::mine`]. Takes no room when empty.
    Reaction,
}

#[derive(Clone, Debug)]
pub struct Style {
    pub fill: Color32,
    pub stroke: Stroke,
    /// The colors of [`Options::mine`].
    pub mine_fill: Color32,
    pub mine_stroke: Stroke,
    pub corner_radius: CornerRadius,
    pub padding: Margin,
    /// The widest it gets, as a share of the room it is given.
    pub max_width: f32,
    /// How far the reactions reach up over the frame's bottom edge.
    pub reaction_overlap: f32,
    /// How far in from the frame's corner the reactions start.
    pub reaction_inset: f32,
}
impl Style {
    pub fn new(theme: &Theme) -> Self {
        Self {
            fill: theme.colors.bg.subtle,
            stroke: Stroke::new(1.0, theme.colors.bg.accent),
            mine_fill: theme.colors.bg.accent,
            mine_stroke: Stroke::NONE,
            corner_radius: CornerRadius::same((theme.corner_radius.xl * 1.25) as u8),
            padding: Margin::symmetric(16, 10),
            max_width: 0.8,
            reaction_overlap: 6.0,
            reaction_inset: 12.0,
        }
    }
    pub fn fill(mut self, fill: Color32, stroke: Stroke) -> Self {
        self.fill = fill;
        self.stroke = stroke;
        self
    }
    pub fn mine_fill(mut self, fill: Color32, stroke: Stroke) -> Self {
        self.mine_fill = fill;
        self.mine_stroke = stroke;
        self
    }
    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.corner_radius = corner_radius;
        self
    }
    pub fn padding(mut self, padding: Margin) -> Self {
        self.padding = padding;
        self
    }
    pub fn max_width(mut self, share: f32) -> Self {
        self.max_width = share;
        self
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// The user's own message.
    pub mine: bool,
}
impl Options {
    pub fn mine(mut self, mine: bool) -> Self {
        self.mine = mine;
        self
    }
}

/// Draws the bubble at the top left of `ui`; `draw` is called for each [`Part`].
pub fn render(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    style: Style,
    options: Options,
    mut draw: impl FnMut(&mut Ui, Part),
) -> egui::Response {
    let id = ui.make_persistent_id(("egcpkg_bubble", &id_salt));
    let (fill, stroke) = if options.mine {
        (style.mine_fill, style.mine_stroke)
    } else {
        (style.fill, style.stroke)
    };
    let room = ui.available_width();
    let inner = (room * style.max_width - style.padding.sum().x - 2.0 * stroke.width).max(0.0);
    let frame = Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(style.corner_radius)
        .inner_margin(style.padding)
        .show(ui, |ui| {
            ui.set_max_width(inner);
            draw(ui, Part::Content);
        })
        .response;
    let edge = frame.rect;
    let max = vec2(room, f32::INFINITY);
    let top = edge.bottom() - style.reaction_overlap;
    let (reaction, ()) = if options.mine {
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
