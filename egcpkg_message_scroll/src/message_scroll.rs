//! A header, a message list that follows the bottom, and a footer, filling the space
//! they are given.
//!
//! The list is a `scroll_area` with `stick_to_bottom`: new messages, and a reply that
//! grows as it streams in, stay in view while the reader is at the bottom; scrolling up
//! stops that, and scrolling back down starts it again. Put a `virtual_list` in it for
//! long chats.
//!
//! While the list is scrolled up, a button over its bottom edge goes back to the latest
//! message. [`MessageScroll::jump_button`] `false` hands that place to the caller's own button,
//! as [`Part::Jump`]; any button anywhere can do the same with [`scroll_to_bottom`].
//!
//! ```ignore
//! let r = MessageScroll::new("chat").show(ui, |ui, part| match part {
//!     Part::Header => draw_header(ui),
//!     Part::Body => draw_messages(ui),
//!     Part::Footer => draw_composer(ui),
//!     Part::Jump(_) => {}
//! });
//! if r.reached_top {
//!     load_older_messages();
//! }
//! ```
use egui::{Align, Color32, Context, Id, Layout, Rect, Sense, Ui, UiBuilder, vec2};
use egui_component::{
    components::{
        icon_button::{IconButton, IconButtonStyle},
        scroll_area::{self, ScrollArea, ScrollAreaStyle},
    },
    theme::ButtonVariant,
};

/// The parts [`MessageScroll::show`] asks its drawing function for, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Above the list, as wide as the whole.
    Header,
    /// The list's content, inside its scroll area: the messages.
    Body,
    /// Below the list, as wide as the whole, such as a composer.
    Footer,
    /// With [`MessageScroll::jump_button`] `false`, while the list is not at the bottom: the
    /// place of the button back to the latest message, over the list's bottom edge and
    /// centered. The id is the list's, for [`scroll_to_bottom`].
    Jump(Id),
}

/// How a [`MessageScroll`] looks.
#[derive(Clone, Debug)]
pub struct MessageScrollStyle {
    /// The list's scroll area; its `inner_frame` margin is the room around the messages.
    pub scroll: ScrollAreaStyle,
    /// The button back to the latest message.
    pub jump: IconButtonStyle,
    /// Its icon.
    pub jump_icon: egui::ImageSource<'static>,
    /// Between the list's bottom edge and the button.
    pub jump_margin: f32,
    /// While the list is not at the bottom, its content fades out toward its bottom
    /// edge over this height, into `fade_color`. `0.0` draws no fade.
    pub fade: f32,
    pub fade_color: Color32,
}
impl MessageScrollStyle {
    /// Starts a [`MessageScrollStyleBuilder`]; its `build(ui)` gives the theme's `MessageScrollStyle`, light or dark as `ui` is.
    pub fn builder() -> MessageScrollStyleBuilder {
        MessageScrollStyleBuilder::default()
    }
}

/// From the theme `ui` draws with: a round button in the page's colors.
#[derive(Clone, Copy, Debug, Default)]
#[must_use]
pub struct MessageScrollStyleBuilder {}

impl MessageScrollStyleBuilder {
    /// The `MessageScrollStyle` from the theme set with `egui_component::set_theme`, light or dark as `ui` is.
    pub fn build(self, ui: &Ui) -> MessageScrollStyle {
        let theme = egui_component::theme::current(ui);
        let mut jump = IconButtonStyle::builder()
            .variant(ButtonVariant::Surface)
            .build(ui);
        jump.palette.fill = theme.colors.bg.base;
        jump.palette.hover_fill = theme.colors.bg.subtle;
        jump.palette.active_fill = theme.colors.bg.accent;
        jump.palette.text_color = theme.colors.fg.base;
        jump.palette.stroke = egui::Stroke::new(1.0, theme.colors.gray.l1);
        jump.corner_radius = egui::CornerRadius::same(u8::MAX);
        jump.icon_size = 16.0;
        let mut scroll = ScrollAreaStyle::builder().build(ui);
        scroll.inner_frame = scroll
            .inner_frame
            .inner_margin(egui::Margin::symmetric(20, 16));
        MessageScrollStyle {
            scroll,
            jump,
            jump_icon: egui::include_image!("../assets/arrow_down.svg"),
            jump_margin: 12.0,
            fade: 32.0,
            fade_color: theme.colors.bg.base,
        }
    }
}

/// A header, a message list that follows the bottom, and a footer.
pub struct MessageScroll {
    id_salt: egui::IdSalt,
    style: Option<MessageScrollStyle>,
    jump_button: bool,
    jump_label: String,
}
impl MessageScroll {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: egui::IdSalt::new(("egcpkg_message_scroll", id_salt)),
            style: None,
            jump_button: true,
            jump_label: "Scroll to the latest message".to_owned(),
        }
    }
    /// The look; from the theme when not set.
    pub fn style(mut self, style: MessageScrollStyle) -> Self {
        self.style = Some(style);
        self
    }
    /// Draw the built-in button back to the latest message (the default). `false` asks
    /// for [`Part::Jump`] instead.
    pub fn jump_button(mut self, jump_button: bool) -> Self {
        self.jump_button = jump_button;
        self
    }
    /// The built-in button's accessible name.
    pub fn jump_label(mut self, label: impl Into<String>) -> Self {
        self.jump_label = label.into();
        self
    }
}

/// What a [`MessageScroll`] did this frame.
pub struct MessageScrollResponse {
    /// The list's: its id is the same every frame, for [`scroll_to_bottom`] and
    /// [`at_bottom`].
    pub response: egui::Response,
    /// The list shows its last message.
    pub at_bottom: bool,
    /// The list has just reached its top: load older messages, and insert them before
    /// the others. The view stays where it is while they come in above. True once each
    /// time the top is reached, including when the list opens shorter than its view.
    pub reached_top: bool,
}

/// What one frame leaves for the next, by the list's id.
#[derive(Clone, Copy, Default)]
struct Edges {
    at_top: bool,
    at_bottom: bool,
    /// The top was reached, not reported yet.
    pending_top: bool,
}

/// Scrolls the list whose [`MessageScrollResponse`] has `id` to its latest message on its next frame,
/// and follows it from there: what the built-in button does.
pub fn scroll_to_bottom(ctx: &Context, id: Id) {
    scroll_area::scroll_to_bottom(ctx, id);
}

/// Whether the list whose [`MessageScrollResponse`] has `id` showed its last message when it was last
/// drawn; `true` before it is drawn.
pub fn at_bottom(ctx: &Context, id: Id) -> bool {
    ctx.data(|d| d.get_temp::<Edges>(id))
        .is_none_or(|e| e.at_bottom)
}

impl MessageScroll {
    /// Draws the header, the list and the footer into all the room `ui` has left. `draw`
    /// is called for each [`Part`].
    pub fn show(self, ui: &mut Ui, mut draw: impl FnMut(&mut Ui, Part)) -> MessageScrollResponse {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| MessageScrollStyle::builder().build(ui));
        let options = self;
        let salt = ui.make_persistent_id(options.id_salt);
        let whole = ui.available_rect_before_wrap();
        let mut outer = ui.new_child(
            UiBuilder::new()
                .id_salt(salt)
                .max_rect(whole)
                .layout(Layout::top_down(Align::Min)),
        );
        outer.spacing_mut().item_spacing.y = 0.0;
        // The footer sits on the bottom edge, at the height it had last time.
        let (footer, ()) = crate::placed(
            &mut outer,
            salt.with("footer"),
            whole.size(),
            |size| whole.left_bottom() - vec2(0.0, size.y),
            |ui| draw(ui, Part::Footer),
        );
        draw(&mut outer, Part::Header);
        let body = Rect::from_min_max(
            egui::pos2(whole.left(), outer.cursor().top()),
            egui::pos2(whole.right(), footer.top().max(outer.cursor().top())),
        );
        let mut list = outer.new_child(
            UiBuilder::new()
                .id_salt(salt.with("body"))
                .max_rect(body)
                .layout(Layout::top_down(Align::Min)),
        );
        let mut edges = Edges::default();
        let pad = style.scroll.inner_frame.inner_margin;
        let response = ScrollArea::vertical()
            .id_salt(salt.with("list"))
            .style(style.scroll.clone())
            .max_height(body.height())
            .min_height(body.height())
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(&mut list, |ui| {
                let top = ui.max_rect().top();
                draw(ui, Part::Body);
                let clip = ui.clip_rect();
                // The content's edges, its padding included.
                edges.at_top = top - f32::from(pad.top) >= clip.top() - 0.5;
                edges.at_bottom =
                    ui.min_rect().bottom() + f32::from(pad.bottom) <= clip.bottom() + 0.5;
            })
            .response;
        let id = response.id;
        // A pass drawn again is not seen: it neither shows the button nor starts its fade.
        if ui.ctx().will_discard() {
            ui.allocate_rect(whole, Sense::hover());
            return MessageScrollResponse {
                response,
                at_bottom: edges.at_bottom,
                reached_top: false,
            };
        }
        let shown = ui
            .ctx()
            .animate_bool_with_time(id.with("jump"), !edges.at_bottom, 0.15);
        let view = response.rect;
        if style.fade > 0.0 && shown > 0.0 {
            fade(
                &outer,
                view,
                style.fade,
                style.fade_color.gamma_multiply(shown),
            );
        }
        if shown > 0.0 {
            let mut place = outer.new_child(
                UiBuilder::new()
                    .id_salt(salt.with("jump"))
                    .max_rect(view.shrink(style.jump_margin))
                    .layout(Layout::bottom_up(Align::Center)),
            );
            place.set_opacity(shown);
            if options.jump_button {
                let button = place
                    .add(
                        IconButton::new(style.jump_icon.clone(), &options.jump_label)
                            .style(style.jump),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if button.clicked() {
                    scroll_to_bottom(ui.ctx(), id);
                }
            } else {
                draw(&mut place, Part::Jump(id));
            }
        }
        // Reaching the top is reported in a frame's first pass, as ECML runs handlers only
        // then; reached in a later pass, it is reported in the next frame.
        let mut reached_top = false;
        let last = ui.data(|d| d.get_temp::<Edges>(id)).unwrap_or_default();
        edges.pending_top = last.pending_top || edges.at_top && !last.at_top;
        if edges.pending_top {
            if ui.ctx().current_pass_index() == 0 {
                reached_top = true;
                edges.pending_top = false;
            } else {
                ui.ctx().request_repaint();
            }
        }
        ui.data_mut(|d| d.insert_temp(id, edges));
        ui.allocate_rect(whole, Sense::hover());
        crate::repaint_if_discard_denied(ui.ctx());
        MessageScrollResponse {
            response,
            at_bottom: edges.at_bottom,
            reached_top,
        }
    }
}

/// Paints a fade from clear to `color` over the bottom `height` of `rect`.
fn fade(ui: &Ui, rect: Rect, height: f32, color: Color32) {
    let band = Rect::from_min_max(
        egui::pos2(rect.left(), rect.bottom() - height.min(rect.height())),
        rect.max,
    );
    let mut mesh = egui::Mesh::default();
    let clear = Color32::TRANSPARENT;
    mesh.colored_vertex(band.left_top(), clear);
    mesh.colored_vertex(band.right_top(), clear);
    mesh.colored_vertex(band.right_bottom(), color);
    mesh.colored_vertex(band.left_bottom(), color);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(mesh);
}
