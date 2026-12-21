//! The layout of one message: an avatar, the content, an aside beside it and a footer
//! below it. The user's own messages ([`Message::mine`]) are mirrored, on the right.
//!
//! ```text
//!  others                         mine
//!  [avatar] [content] [aside]            [aside] [content] [avatar]
//!           [footer]                             [footer]
//! ```
//!
//! What the content is, a [`bubble`](crate::bubble) or anything else, is the caller's.
//! Parts that draw nothing take no room, except the avatar's column: a
//! [`continued`](Message::continued) message, one of several from the same sender, keeps
//! it empty so its content lines up with the first one's.
use egui::{Align, Id, Layout, Rect, Sense, Ui, UiBuilder, Vec2, pos2, vec2};

/// The parts [`Message::show`] asks its drawing function for, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// At the top of the avatar's column, [`MessageStyle::avatar_width`] wide. Not asked for
    /// without [`Message::avatar`] or with [`Message::continued`].
    Avatar,
    /// The message itself, as wide as it needs up to the room left.
    Content,
    /// Beside the content, toward the middle, on its bottom edge: a time, a status, or
    /// actions.
    Aside,
    /// Below the content, on its side.
    Footer,
}

/// How a [`Message`] is laid out.
#[derive(Clone, Debug, PartialEq)]
pub struct MessageStyle {
    pub avatar_width: f32,
    /// Between the avatar, the content and the aside.
    pub item_spacing: f32,
    /// Between the content and the footer.
    pub footer_spacing: f32,
    /// Above a message.
    pub space: f32,
    /// Above a [`continued`](Message::continued) message.
    pub continued_space: f32,
}
impl MessageStyle {
    /// Starts a [`MessageStyleBuilder`]; its `build(ui)` gives the theme's `MessageStyle`, light or dark as `ui` is.
    pub fn builder() -> MessageStyleBuilder {
        MessageStyleBuilder::default()
    }
}

/// From the theme `ui` draws with: the avatar column is a medium avatar wide.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct MessageStyleBuilder {}

impl MessageStyleBuilder {
    /// The `MessageStyle` from the theme set with `egui_component::set_theme`, light or dark as `ui` is.
    pub fn build(self, ui: &Ui) -> MessageStyle {
        MessageStyle {
            avatar_width: egui_component::theme::current(ui).avatar.md.size,
            item_spacing: 8.0,
            footer_spacing: 4.0,
            space: 16.0,
            continued_space: 4.0,
        }
    }
}

/// One message: avatar, content, aside and footer.
///
/// ```ignore
/// Message::new(id).mine(true).avatar(true).show(ui, |ui, part| match part {
///     Part::Avatar => { ui.add(Avatar::new("AB")); }
///     Part::Content => { Bubble::new(id).mine(true).show(ui, |ui, _| { ui.label(text); }); }
///     Part::Aside | Part::Footer => {}
/// });
/// ```
pub struct Message {
    id_salt: egui::IdSalt,
    mine: bool,
    continued: bool,
    avatar: bool,
    style: Option<MessageStyle>,
}
impl Message {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: egui::IdSalt::new(("egcpkg_message", id_salt)),
            mine: false,
            continued: false,
            avatar: false,
            style: None,
        }
    }
    /// The user's own message: mirrored, on the right.
    pub fn mine(mut self, mine: bool) -> Self {
        self.mine = mine;
        self
    }
    /// Follows a message from the same sender: closer to it, with no avatar.
    pub fn continued(mut self, continued: bool) -> Self {
        self.continued = continued;
        self
    }
    /// Keep a column for the avatar.
    pub fn avatar(mut self, avatar: bool) -> Self {
        self.avatar = avatar;
        self
    }
    /// The layout; from the theme when not set.
    pub fn style(mut self, style: MessageStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Draws one message across the width of `ui`; `draw` is called for each [`Part`].
    pub fn show(self, ui: &mut Ui, mut draw: impl FnMut(&mut Ui, Part)) -> egui::Response {
        let id = ui.make_persistent_id(self.id_salt);
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| MessageStyle::builder().build(ui));
        let options = &self;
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
            style.avatar_width + style.item_spacing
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
            aside_last.x + style.item_spacing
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
                    content.left() - style.item_spacing - size.x
                } else {
                    content.right() + style.item_spacing
                };
                pos2(x, (content.bottom() - size.y).max(top))
            },
            |ui| draw(ui, Part::Aside),
        );
        if aside.is_positive() {
            bottom = bottom.max(aside.bottom());
        }

        let below = content.bottom().max(aside.bottom()) + style.footer_spacing;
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
