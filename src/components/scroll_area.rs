//! A scroll area with this crate's scrollbar, like egui's `ScrollArea`.
use egui::{Context, Frame, Id, InnerResponse, Sense, Ui};

use crate::{components::request, components::utils::card_frame, theme::Theme};

/// How a [`ScrollArea`] looks around its viewport.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScrollAreaStyle {
    /// Around the viewport and its scrollbar.
    pub outer_frame: Frame,
    /// Padding inside the viewport. Unlike `outer_frame` margins, it does not inset the
    /// scrollbar or shrink the scrollable surface.
    pub inner_frame: Frame,
}
style_builder! {
    /// A plain viewport, or with `framed` one inside the theme's card frame with a
    /// little padding.
    ScrollAreaStyle => ScrollAreaStyleBuilder {
        /// Inside the theme's card frame with a little padding; a plain viewport unless set.
        framed: bool = false,
    }
    |theme, b| ScrollAreaStyle::of(theme, b.framed)
}

impl ScrollAreaStyle {
    pub(crate) fn of(theme: &Theme, framed: bool) -> Self {
        if framed {
            Self {
                outer_frame: card_frame(theme, crate::theme::CardSize::Md)
                    .inner_margin(egui::Margin::symmetric(4, 8)),
                inner_frame: Frame::NONE.inner_margin(egui::Margin::same(4)),
            }
        } else {
            Self::default()
        }
    }
}

/// A scroll area with this crate's scrollbar style, or the surrounding one with
/// [`global_style`](Self::global_style), like egui's `ScrollArea`.
///
/// ```ignore
/// ScrollArea::vertical().max_height(240.0).show(ui, |ui| { .. });
/// ```
#[must_use = "show it with `.show(ui, |ui| ..)`"]
pub struct ScrollArea {
    axes: [bool; 2],
    id_salt: egui::IdSalt,
    style: Option<ScrollAreaStyle>,
    max_height: Option<f32>,
    min_height: Option<f32>,
    auto_shrink: [bool; 2],
    scroll_offset: Option<egui::Vec2>,
    stick_to_bottom: bool,
    global_style: bool,
}
impl ScrollArea {
    fn new(axes: [bool; 2]) -> Self {
        Self {
            axes,
            id_salt: egui::IdSalt::new("scroll_area"),
            style: None,
            max_height: None,
            min_height: None,
            auto_shrink: [true, true],
            scroll_offset: None,
            stick_to_bottom: false,
            global_style: false,
        }
    }

    pub fn vertical() -> Self {
        Self::new([false, true])
    }

    pub fn horizontal() -> Self {
        Self::new([true, false])
    }

    pub fn both() -> Self {
        Self::new([true, true])
    }

    /// Tells scroll areas in the same `Ui` apart, and keeps the scroll position.
    /// Defaults to `"scroll_area"`.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = egui::IdSalt::new(id_salt);
        self
    }

    /// Defaults to a plain viewport, [`ScrollAreaStyle::default`].
    pub fn style(mut self, style: ScrollAreaStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// The viewport's height cap, useful inside long documents. Defaults to the
    /// available height.
    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.0));
        self
    }

    /// The viewport's least height, also inside another scroll area. Defaults to 64.
    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = Some(height.max(0.0));
        self
    }

    /// Shrink to the content on each axis, like egui's. Defaults to `[true, true]`.
    pub fn auto_shrink(mut self, axes: [bool; 2]) -> Self {
        self.auto_shrink = axes;
        self
    }

    /// Apply an explicit offset for this frame, e.g. when switching pages.
    pub fn scroll_offset(mut self, offset: egui::Vec2) -> Self {
        self.scroll_offset = Some(offset);
        self
    }

    /// Follow the bottom, like egui's `ScrollArea::stick_to_bottom`: while the view is at
    /// the bottom, or the content fits, it stays there as the content grows, in the same
    /// frame. Scrolling up stops following; scrolling back to the bottom, or
    /// [`scroll_to_bottom`], resumes it. An area starts out following. Set it every
    /// frame. A `virtual_list` whose rows are measured for the first time may land on the
    /// bottom a frame later. While following, a `virtual_list` inside keeps the bottom in
    /// view instead of the rows near the top.
    pub fn stick_to_bottom(mut self, stick: bool) -> Self {
        self.stick_to_bottom = stick;
        self
    }

    /// Keep the scrollbar style of the surrounding `Ui`, which usually comes from the
    /// global style, instead of applying this crate's. Use it to style scrollbars
    /// yourself (for example with `ctx.global_style_mut`) while keeping this component's
    /// sizing and frames; [`mutate_style`] makes this crate's style global instead.
    pub fn global_style(mut self, global_style: bool) -> Self {
        self.global_style = global_style;
        self
    }

    /// The id of the [`show`](Self::show) response of the area with `id_salt` in `ui`,
    /// for [`scroll_to_bottom`].
    pub fn id(ui: &Ui, id_salt: impl egui::AsIdSalt) -> Id {
        ui.make_persistent_id(("egui_component_scroll_area", egui::IdSalt::new(id_salt)))
    }
}

/// A request to [`scroll_to_bottom`]: how many passes have tried it.
#[derive(Clone, Copy)]
struct ScrollToBottom(u8);

/// Scrolls the scroll area whose `Response` has `id` to the bottom, the next time it is
/// drawn. Use the `Response` that [`ScrollArea::show`] returned (or [`ScrollArea::id`]),
/// or `View::response` for an ECML
/// `<scroll_area>`.
///
/// Content that changes height as it is drawn there, such as a `virtual_list` measuring
/// rows for the first time, moves the bottom; the area tries again for a few passes
/// until it lands on it. With [`ScrollArea::stick_to_bottom`] it then follows the bottom.
pub fn scroll_to_bottom(ctx: &Context, id: Id) {
    request::send(ctx, id, ScrollToBottom(0));
}

impl ScrollArea {
    /// Draws the area around `add_contents`.
    ///
    /// The response is of the whole area, frame included. Its id is the same every
    /// frame, so it can be sent requests such as [`scroll_to_bottom`].
    ///
    /// This crate's scrollbar style is applied to the `Ui` that hosts the content, so any
    /// native `egui::ScrollArea` nested inside inherits it as well (a 6pt bar floating
    /// over the content, shown while the pointer is over the area). Wrap the nested area
    /// in `ui.scope(|ui| { ui.spacing_mut().scroll = ...; ... })` if it needs a
    /// different look.
    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let ScrollArea {
            axes,
            id_salt,
            style,
            max_height,
            min_height,
            auto_shrink,
            scroll_offset,
            stick_to_bottom,
            global_style,
        } = self;
        let style = style.unwrap_or_default();
        let mut inner = None;
        // The id of the returned response, the same every frame: requests are sent to it,
        // and it keys what one pass leaves for the next.
        let id = ui.make_persistent_id(("egui_component_scroll_area", &id_salt));
        let frame = style.outer_frame.show(ui, |ui| {
            if !global_style {
                // `Frame::show` gives us a child `Ui`, so this style change stays
                // inside the frame and never leaks to the caller's `ui`.
                set_style(ui.style_mut());
            }
            let mut scroll = egui::ScrollArea::new(axes)
                .id_salt(id_salt)
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .max_height(max_height.unwrap_or_else(|| ui.available_height()))
                .min_scrolled_height(
                    min_height
                        .unwrap_or(64.0)
                        .min(max_height.unwrap_or(f32::INFINITY)),
                )
                .auto_shrink(auto_shrink);
            let last = ui.data(|d| d.get_temp::<Last>(id));
            let to_bottom = request::take::<ScrollToBottom>(ui.ctx(), id);
            // Following the bottom as of the last pass; a new area starts out following.
            let following =
                stick_to_bottom && (to_bottom.is_some() || last.is_none_or(|l| l.following));
            // Where this pass is drawn from, when it is set rather than kept. An explicit
            // offset wins over the bottom, and both over a correction asked for on the last
            // pass.
            let set = if let Some(offset) = scroll_offset {
                scroll = scroll.scroll_offset(offset);
                Some(offset.y)
            } else if let Some(last) = last
                && (to_bottom.is_some() || following && last.offset < last.bottom)
            {
                Some(last.bottom)
            } else {
                last.and_then(|l| l.correction)
            };
            if scroll_offset.is_none()
                && let Some(y) = set
            {
                scroll = scroll.vertical_scroll_offset(y);
            }
            // egui keeps the momentum of a wheel or a drag going after an offset is set, which
            // would carry the view away from it again: an offset set here starts at rest.
            if set.is_some()
                && let Some(last) = last
            {
                stop_momentum(ui.ctx(), last.egui_id);
            }
            let start = set.or(last.map(|l| l.offset)).unwrap_or(0.0);
            let output = scroll.show(ui, |ui| {
                let content = scroll_frame(ui);
                ui.data_mut(|d| {
                    d.get_temp_mut_or_default::<Adjusting>(Id::NULL)
                        .0
                        .push(Entry {
                            content,
                            following,
                            dy: 0.0,
                        })
                });
                style.inner_frame.show(ui, |ui| {
                    inner = Some(add_contents(ui));
                });
            });
            let entry = ui
                .data_mut(|d| d.get_temp_mut_or_default::<Adjusting>(Id::NULL).0.pop())
                .expect("pushed above");
            let bottom = (output.content_size.y - output.inner_rect.height()).max(0.0);
            // The offset input left, before content that changed height moves it.
            let offset = output.state.clamped_offset().y;
            let at_bottom = offset >= bottom - 0.5;
            // Scrolling up stops following; reaching the bottom starts it again. Content that
            // grows below leaves the offset where it was, and keeps following.
            let following = stick_to_bottom
                && (at_bottom || following && scroll_offset.is_none() && offset >= start - 0.5);
            let mut again = following && !at_bottom;
            // A request without following: try again, a few times, while the content still
            // changes height on the way.
            if let Some(ScrollToBottom(tries)) = to_bottom
                && !following
                && !at_bottom
                && tries < 4
            {
                again |= tries == 0;
                request::send(ui.ctx(), id, ScrollToBottom(tries + 1));
            }
            // Drawn away from the bottom it is to show: draw the frame again from there.
            if again {
                ui.ctx().request_discard("scroll_area: the bottom moved");
            }
            ui.data_mut(|d| {
                d.insert_temp(
                    id,
                    Last {
                        bottom,
                        offset,
                        following,
                        correction: (entry.dy != 0.0)
                            .then(|| output.state.unclamped_offset().y + entry.dy),
                        egui_id: output.id,
                    },
                )
            });
        });
        InnerResponse::new(
            inner.expect("the content is drawn"),
            ui.interact(frame.response.rect, id, Sense::hover()),
        )
    }
}

/// Stops the kinetic scrolling of the egui scroll area `id`, keeping the rest of its state.
/// egui offers no way to set the velocity; it is the one field, with the bounce of the
/// same fling, that its state does not serialize.
fn stop_momentum(ctx: &Context, id: Id) {
    let Some(state) = egui::scroll_area::State::load(ctx, id) else {
        return;
    };
    if state.velocity() == egui::Vec2::ZERO {
        return;
    }
    let at_rest =
        serde_json::to_value(state).and_then(serde_json::from_value::<egui::scroll_area::State>);
    if let Ok(at_rest) = at_rest {
        at_rest.store(ctx, id);
    }
}

/// What one pass of a scroll area leaves for the next.
#[derive(Clone, Copy)]
struct Last {
    /// The largest vertical offset.
    bottom: f32,
    /// The vertical offset.
    offset: f32,
    /// Whether it follows the bottom (see [`ScrollArea::stick_to_bottom`]).
    following: bool,
    /// The offset its content asked for, through [`adjust`].
    correction: Option<f32>,
    /// The id of its `egui::ScrollArea`, whose state holds the momentum.
    egui_id: Id,
}

/// The innermost egui scroll area `ui` is in: the unique id of its content `Ui`.
fn scroll_frame(ui: &Ui) -> Option<Id> {
    ui.stack()
        .iter()
        .find(|frame| frame.kind() == Some(egui::UiKind::ScrollArea))
        .map(|frame| frame.unique_id)
}

/// The scroll areas of this crate being drawn, innermost last.
#[derive(Clone, Default)]
struct Adjusting(Vec<Entry>);
#[derive(Clone)]
struct Entry {
    /// The unique id of its content `Ui`.
    content: Option<Id>,
    /// Whether it follows the bottom (see [`ScrollArea::stick_to_bottom`]).
    following: bool,
    /// The change of its offset that its content asked for.
    dy: f32,
}

/// Whether `ui` is directly in one of this crate's scroll areas, which [`adjust`] moves,
/// and it is not following the bottom, which egui keeps in view itself.
pub(crate) fn adjustable(ui: &Ui) -> bool {
    let content = scroll_frame(ui);
    content.is_some()
        && ui.data_mut(|d| {
            d.get_temp_mut_or_default::<Adjusting>(Id::NULL)
                .0
                .last()
                .is_some_and(|e| e.content == content && !e.following)
        })
}

/// Whether `ui` is directly in one of this crate's scroll areas that follows the bottom
/// (see [`ScrollArea::stick_to_bottom`]).
pub(crate) fn following(ui: &Ui) -> bool {
    let content = scroll_frame(ui);
    content.is_some()
        && ui.data_mut(|d| {
            d.get_temp_mut_or_default::<Adjusting>(Id::NULL)
                .0
                .last()
                .is_some_and(|e| e.content == content && e.following)
        })
}

/// Moves the scroll area `ui` is in by `dy` before the next pass draws, so a pass drawn
/// again already shows it; `virtual_list` keeps the rows in view still with it. egui's own
/// `scroll_with_delta` shows a pass or two later.
///
/// Works only where [`adjustable`] is true; returns `false` elsewhere.
pub(crate) fn adjust(ui: &Ui, dy: f32) -> bool {
    let Some(content) = scroll_frame(ui) else {
        return false;
    };
    ui.data_mut(|d| {
        match d
            .get_temp_mut_or_default::<Adjusting>(Id::NULL)
            .0
            .last_mut()
        {
            Some(e) if e.content == Some(content) && !e.following => {
                e.dy += dy;
                true
            }
            _ => false,
        }
    })
}

/// Makes this crate's scrollbar style the global one.
pub fn mutate_style(ctx: &Context) {
    ctx.global_style_mut(set_style);
}

pub(super) fn set_style(style: &mut egui::Style) {
    let scroll = &mut style.spacing.scroll;
    // The bar floats over the content, so it takes no room beside it, and keeps one width.
    scroll.floating = true;
    scroll.floating_allocated_width = 0.0;
    scroll.bar_width = 6.0;
    scroll.floating_width = 6.0;
    scroll.bar_inner_margin = 0.0;
    scroll.bar_outer_margin = 2.0;
    scroll.foreground_color = false;
    // No track; the handle shows while the pointer is over the area, which covers
    // scrolling with a wheel, a touchpad or a drag, and is hidden otherwise.
    scroll.dormant_background_opacity = 0.0;
    scroll.active_background_opacity = 0.0;
    scroll.interact_background_opacity = 0.0;
    scroll.dormant_handle_opacity = 0.0;
    scroll.active_handle_opacity = 1.0;
    scroll.interact_handle_opacity = 1.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_takes_no_room_from_the_content() {
        let ctx = Context::default();
        let mut widths = (0.0, 0.0);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(640.0, 480.0),
                )),
                ..Default::default()
            },
            |ui| {
                widths.0 = ui.available_width();
                ScrollArea::vertical()
                    .id_salt("floating-bar")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        widths.1 = ui.available_width();
                        ui.allocate_space(egui::vec2(10.0, 1500.0));
                    });
            },
        );
        output.textures_delta.clear();
        assert!((widths.0 - widths.1).abs() < 0.5, "{widths:?}");
    }

    #[test]
    fn padding_keeps_the_viewport_at_the_parent_edges() {
        let ctx = Context::default();
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(640.0, 480.0),
                )),
                ..Default::default()
            },
            |ui| {
                let available = ui.available_rect_before_wrap();
                let mut content_origin = egui::Pos2::ZERO;
                let response = ui.scope(|ui| {
                    ScrollArea::vertical()
                        .id_salt("padded-viewport")
                        .auto_shrink([false, false])
                        .style(ScrollAreaStyle {
                            inner_frame: Frame::NONE.inner_margin(egui::Margin::same(24)),
                            ..Default::default()
                        })
                        .show(ui, |ui| {
                            content_origin = ui.next_widget_position();
                            ui.allocate_space(egui::vec2(120.0, 1500.0));
                        });
                });
                assert!((response.response.rect.right() - available.right()).abs() < 1.0);
                assert!((response.response.rect.bottom() - available.bottom()).abs() < 1.0);
                assert!((content_origin.x - available.left() - 24.0).abs() < 1.0);
                assert!((content_origin.y - available.top() - 24.0).abs() < 1.0);
            },
        )
        .textures_delta
        .clear();
    }

    /// Draws `rows` rows 30 high in a scroll area 200 high that follows the bottom, and
    /// returns where the first and the last row are, from the top of the view.
    fn rows_in_view(ctx: &Context, frame: u32, rows: u32) -> (f32, f32) {
        let mut ends = (0.0, 0.0);
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(300.0, 200.0),
                )),
                time: Some(f64::from(frame) / 60.0),
                ..Default::default()
            },
            |ui| {
                let mut drawn = Vec::new();
                let response = ScrollArea::vertical()
                    .id_salt("following")
                    .max_height(200.0)
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for _ in 0..rows {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(100.0, 30.0), Sense::hover());
                            drawn.push(rect);
                        }
                    })
                    .response;
                let top = response.rect.top();
                ends = (
                    drawn.first().unwrap().top() - top,
                    drawn.last().unwrap().bottom() - top,
                );
            },
        )
        .drop_without_applying_deltas();
        ends
    }

    #[test]
    fn plain_content_is_followed_from_the_first_frame_as_it_grows() {
        let ctx = Context::default();
        for (frame, rows) in (20..40).enumerate() {
            let (_, last) = rows_in_view(&ctx, frame as u32, rows);
            assert_eq!(last, 200.0, "{rows} rows on frame {frame}");
        }
    }

    #[test]
    fn content_shorter_than_the_view_is_followed_once_it_grows_past_it() {
        let ctx = Context::default();
        for (frame, rows) in (1..20).enumerate() {
            let (first, last) = rows_in_view(&ctx, frame as u32, rows);
            if rows * 30 <= 200 {
                assert_eq!((first, last), (0.0, rows as f32 * 30.0), "{rows} rows fit");
            } else {
                assert_eq!(last, 200.0, "{rows} rows on frame {frame}");
            }
        }
    }

    #[test]
    fn nested_viewport_respects_explicit_minimum_height() {
        let ctx = Context::default();
        ctx.run_ui(Default::default(), |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                let response = ui.scope(|ui| {
                    ScrollArea::both()
                        .id_salt("nested-height")
                        .min_height(180.0)
                        .max_height(180.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.allocate_space(egui::vec2(200.0, 600.0));
                        });
                });
                assert!((response.response.rect.height() - 180.0).abs() < 1.0);
            });
        })
        .textures_delta
        .clear();
    }
}
