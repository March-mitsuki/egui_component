//! The layout of one message: an avatar, the content, an aside beside it and a footer
//! below it. The user's own messages ([`Options::mine`]) are mirrored, on the right.
//!
//! ```text
//!  others                         mine
//!  [avatar] [content] [aside]            [aside] [content] [avatar]
//!           [footer]                             [footer]
//! ```
//!
//! What the content is, a [`bubble`](crate::bubble) or anything else, is the caller's.
//! Parts that draw nothing take no room, except the avatar's column: a
//! [`continued`](Options::continued) message, one of several from the same sender, keeps
//! it empty so its content lines up with the first one's.
use egui::{Align, Id, Layout, Rect, Sense, Ui, UiBuilder, Vec2, pos2, vec2};
use egui_component::theme::Theme;

/// The parts [`render`] asks its drawing function for, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// At the top of the avatar's column, [`Style::avatar_width`] wide. Not asked for
    /// without [`Options::avatar`] or with [`Options::continued`].
    Avatar,
    /// The message itself, as wide as it needs up to the room left.
    Content,
    /// Beside the content, toward the middle, on its bottom edge: a time, a status, or
    /// actions.
    Aside,
    /// Below the content, on its side.
    Footer,
}

#[derive(Clone, Debug)]
pub struct Style {
    pub avatar_width: f32,
    /// Between the avatar, the content and the aside.
    pub gap: f32,
    /// Between the content and the footer.
    pub footer_gap: f32,
    /// Above a message.
    pub space: f32,
    /// Above a [`continued`](Options::continued) message.
    pub continued_space: f32,
}
impl Style {
    pub fn new(theme: &Theme) -> Self {
        Self {
            avatar_width: theme.avatar.md.size,
            gap: 8.0,
            footer_gap: 4.0,
            space: 16.0,
            continued_space: 4.0,
        }
    }
    pub fn avatar_width(mut self, width: f32) -> Self {
        self.avatar_width = width;
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
    pub fn footer_gap(mut self, gap: f32) -> Self {
        self.footer_gap = gap;
        self
    }
    pub fn space(mut self, space: f32, continued: f32) -> Self {
        self.space = space;
        self.continued_space = continued;
        self
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// The user's own message: mirrored, on the right.
    pub mine: bool,
    /// Follows a message from the same sender: closer to it, with no avatar.
    pub continued: bool,
    /// Keep a column for the avatar.
    pub avatar: bool,
}
impl Options {
    pub fn mine(mut self, mine: bool) -> Self {
        self.mine = mine;
        self
    }
    pub fn continued(mut self, continued: bool) -> Self {
        self.continued = continued;
        self
    }
    pub fn avatar(mut self, avatar: bool) -> Self {
        self.avatar = avatar;
        self
    }
}

/// Draws one message across the width of `ui`; `draw` is called for each [`Part`].
pub fn render(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    style: Style,
    options: Options,
    mut draw: impl FnMut(&mut Ui, Part),
) -> egui::Response {
    let id = ui.make_persistent_id(("egcpkg_message", &id_salt));
    ui.add_space(if options.continued {
        style.continued_space
    } else {
        style.space
    });
    let area = ui.available_rect_before_wrap();
    let top = area.top();
    let mine = options.mine;
    let mut bottom = top;

    let column = if options.avatar {
        style.avatar_width + style.gap
    } else {
        0.0
    };
    if options.avatar && !options.continued {
        let x = if mine {
            area.right() - style.avatar_width
        } else {
            area.left()
        };
        let rect = Rect::from_min_size(pos2(x, top), vec2(style.avatar_width, f32::INFINITY));
        let drawn = fixed(ui, id.with("avatar"), rect, Align::Center, |ui| {
            draw(ui, Part::Avatar)
        });
        bottom = bottom.max(drawn.bottom());
    }
    let (left, right) = if mine {
        (area.left(), area.right() - column)
    } else {
        (area.left() + column, area.right())
    };

    // The aside's width, as last drawn, is kept free beside the content.
    let aside_id = id.with("aside");
    let aside_last = ui
        .data(|d| d.get_temp::<Vec2>(aside_id))
        .unwrap_or(Vec2::ZERO);
    let aside_room = if aside_last.x > 0.0 {
        aside_last.x + style.gap
    } else {
        0.0
    };
    let content_max = vec2((right - left - aside_room).max(0.0), f32::INFINITY);
    let content = side(
        ui,
        id.with("content"),
        mine,
        content_max,
        top,
        left,
        right,
        |ui| draw(ui, Part::Content),
    );
    bottom = bottom.max(content.bottom());

    let (aside, ()) = crate::placed(
        ui,
        aside_id,
        vec2((right - left).max(0.0), f32::INFINITY),
        |size| {
            let x = if mine {
                content.left() - style.gap - size.x
            } else {
                content.right() + style.gap
            };
            pos2(x, (content.bottom() - size.y).max(top))
        },
        |ui| draw(ui, Part::Aside),
    );
    if aside.is_positive() {
        bottom = bottom.max(aside.bottom());
    }

    let below = content.bottom().max(aside.bottom()) + style.footer_gap;
    let (footer_left, footer_right) = if mine {
        (left, content.right())
    } else {
        (content.left(), right)
    };
    let footer = side(
        ui,
        id.with("footer"),
        mine,
        vec2((footer_right - footer_left).max(0.0), f32::INFINITY),
        below,
        footer_left,
        footer_right,
        |ui| draw(ui, Part::Footer),
    );
    if footer.is_positive() {
        bottom = bottom.max(footer.bottom());
    }

    let rect = Rect::from_min_max(area.min, pos2(area.right(), bottom));
    ui.advance_cursor_after_rect(rect);
    ui.interact(rect, id, Sense::hover())
}

/// Draws `add` on the left at `left`, or on the right ending at `right` for `mine`, at
/// most `max` large; returns where it went.
#[allow(clippy::too_many_arguments)]
fn side(
    ui: &mut Ui,
    id: Id,
    mine: bool,
    max: Vec2,
    top: f32,
    left: f32,
    right: f32,
    add: impl FnOnce(&mut Ui),
) -> Rect {
    if mine {
        crate::placed(ui, id, max, |size| pos2(right - size.x, top), add).0
    } else {
        fixed(
            ui,
            id,
            Rect::from_min_size(pos2(left, top), max),
            Align::Min,
            add,
        )
    }
}

/// Draws `add` in `rect`, top down; returns what it took, or an empty rect at the top.
fn fixed(ui: &mut Ui, id: Id, rect: Rect, align: Align, add: impl FnOnce(&mut Ui)) -> Rect {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(rect)
            .layout(Layout::top_down(align)),
    );
    add(&mut child);
    let drawn = child.min_rect();
    if drawn.is_positive() {
        drawn
    } else {
        Rect::from_min_size(rect.min, Vec2::ZERO)
    }
}
