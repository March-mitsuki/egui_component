use egui::{Context, CornerRadius, Frame, Id, Response, Sense, Ui};

use crate::{
    components::{request, utils::CardFrame},
    theme::Theme,
};

#[derive(Clone)]
pub struct Style {
    pub outer_frame: Frame,
    pub inner_frame: Frame,
    /// Optional viewport height cap, useful inside long documents.
    pub max_height: Option<f32>,
    /// Minimum viewport height, including inside another scroll area.
    pub min_height: Option<f32>,
    pub auto_shrink: [bool; 2],
}
impl Style {
    /// A plain viewport without a frame or padding.
    pub fn new(_theme: &Theme) -> Self {
        Self {
            outer_frame: Frame::NONE,
            inner_frame: Frame::NONE,
            max_height: None,
            min_height: None,
            auto_shrink: [true, true],
        }
    }

    /// A viewport inside the theme's card frame, with a little padding.
    pub fn new_with_frame(theme: &Theme) -> Self {
        Self {
            outer_frame: CardFrame::new(theme, crate::theme::CardSize::Md)
                .inner_margin(egui::Margin::symmetric(4, 8))
                .frame,
            inner_frame: Frame::NONE.inner_margin(egui::Margin::same(4)),
            ..Self::new(theme)
        }
    }

    pub fn max_height(mut self, height: f32) -> Self {
        self.max_height = Some(height.max(0.0));
        self
    }

    pub fn min_height(mut self, height: f32) -> Self {
        self.min_height = Some(height.max(0.0));
        self
    }

    pub fn auto_shrink(mut self, axes: [bool; 2]) -> Self {
        self.auto_shrink = axes;
        self
    }

    /// Padding inside the viewport. Unlike `outer_frame` margins, it does not
    /// inset the scrollbar or shrink the scrollable surface.
    pub fn padding(mut self, padding: impl Into<egui::Margin>) -> Self {
        self.inner_frame = self.inner_frame.inner_margin(padding);
        self
    }

    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.outer_frame = self.outer_frame.corner_radius(corner_radius);
        self
    }
}

pub enum ScrollAxes {
    Vertical,
    Horizontal,
    Both,
}

/// Behavior of [`render`] and [`render_global`], separate from visual styling.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Apply an explicit offset for this frame, e.g. when switching pages.
    pub scroll_offset: Option<egui::Vec2>,
    /// Follow the bottom, like egui's `ScrollArea::stick_to_bottom`: while the view is at
    /// the bottom, or the content fits, it stays there as the content grows, in the same
    /// frame. Scrolling up stops following; scrolling back to the bottom, or
    /// [`scroll_to_bottom`], resumes it. An area starts out following. Pass it every
    /// frame. A `virtual_list` whose rows are measured for the first time may land on the
    /// bottom a frame later. While following, a `virtual_list` inside keeps the bottom in view instead of
    /// the rows near the top.
    pub stick_to_bottom: bool,
}
impl Options {
    pub fn scroll_offset(mut self, offset: egui::Vec2) -> Self {
        self.scroll_offset = Some(offset);
        self
    }

    pub fn stick_to_bottom(mut self, stick: bool) -> Self {
        self.stick_to_bottom = stick;
        self
    }
}

/// A request to [`scroll_to_bottom`]: how many passes have tried it.
#[derive(Clone, Copy)]
struct ScrollToBottom(u8);

/// Scrolls the scroll area whose `Response` has `id` to the bottom, the next time it is
/// drawn. Use the `Response` that [`render`] returned, or `View::response` for an ECML
/// `<scroll_area>`. See [`request`](super::request) for how requests are kept.
///
/// Content that changes height as it is drawn there, such as a `virtual_list` measuring
/// rows for the first time, moves the bottom; the area tries again for a few passes
/// until it lands on it. With [`Options::stick_to_bottom`] it then follows the bottom.
pub fn scroll_to_bottom(ctx: &Context, id: Id) {
    request::send(ctx, id, ScrollToBottom(0));
}

/// Render a scroll area that keeps the scrollbar style of the surrounding `Ui`, which
/// usually comes from the global style.
///
/// Use it to style scrollbars yourself (for example with `ctx.global_style_mut`) while
/// keeping this component's sizing and frames. [`render`] applies this crate's scrollbar
/// style instead; [`mutate_style`] makes that style global.
pub fn render_global(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    scroll_axes: ScrollAxes,
    renderer: impl FnOnce(&mut Ui),
    style: Style,
    options: Options,
) -> Response {
    show(ui, id_salt, scroll_axes, renderer, style, options, false)
}

/// Render a scroll area with this crate's scrollbar style.
///
/// Returns the response of the whole area, frame included. Its id is the same every
/// frame, so it can be sent requests such as [`scroll_to_bottom`].
///
/// The scrollbar style is applied to the `Ui` that hosts the content, so any
/// native `egui::ScrollArea` nested inside `renderer` inherits it as well
/// (a 6pt bar floating over the content, shown while the pointer is over the
/// area). Wrap the nested area in `ui.scope(|ui| { ui.spacing_mut().scroll = ...; ... })`
/// if it needs a different look.
pub fn render(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    scroll_axes: ScrollAxes,
    renderer: impl FnOnce(&mut Ui),
    style: Style,
    options: Options,
) -> Response {
    show(ui, id_salt, scroll_axes, renderer, style, options, true)
}

fn show(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    scroll_axes: ScrollAxes,
    renderer: impl FnOnce(&mut Ui),
    style: Style,
    options: Options,
    own_style: bool,
) -> Response {
    // The id of the returned response, the same every frame: requests are sent to it,
    // and it keys what one pass leaves for the next.
    let id = ui.make_persistent_id(("egui_component_scroll_area", &id_salt));
    let frame = style.outer_frame.show(ui, |ui| {
        if own_style {
            // `Frame::show` gives us a child `Ui`, so this style change stays
            // inside the frame and never leaks to the caller's `ui`.
            set_style(ui.style_mut());
        }
        let scroll_axes = match scroll_axes {
            ScrollAxes::Vertical => [false, true],
            ScrollAxes::Horizontal => [true, false],
            ScrollAxes::Both => [true, true],
        };
        let mut scroll = egui::ScrollArea::new(scroll_axes)
            .id_salt(id_salt)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
            .max_height(style.max_height.unwrap_or_else(|| ui.available_height()))
            .min_scrolled_height(
                style
                    .min_height
                    .unwrap_or(64.0)
                    .min(style.max_height.unwrap_or(f32::INFINITY)),
            )
            .auto_shrink(style.auto_shrink);
        let last = ui.data(|d| d.get_temp::<Last>(id));
        let to_bottom = request::take::<ScrollToBottom>(ui.ctx(), id);
        // Following the bottom as of the last pass; a new area starts out following.
        let following =
            options.stick_to_bottom && (to_bottom.is_some() || last.is_none_or(|l| l.following));
        // Where this pass is drawn from, when it is set rather than kept. An explicit
        // offset wins over the bottom, and both over a correction asked for on the last
        // pass.
        let set = if let Some(offset) = options.scroll_offset {
            scroll = scroll.scroll_offset(offset);
            Some(offset.y)
        } else if let Some(last) = last
            && (to_bottom.is_some() || following && last.offset < last.bottom)
        {
            Some(last.bottom)
        } else {
            last.and_then(|l| l.correction)
        };
        if options.scroll_offset.is_none()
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
                renderer(ui);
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
        let following = options.stick_to_bottom
            && (at_bottom || following && options.scroll_offset.is_none() && offset >= start - 0.5);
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
    ui.interact(frame.response.rect, id, Sense::hover())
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
    /// Whether it follows the bottom (see [`Options::stick_to_bottom`]).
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
    /// Whether it follows the bottom (see [`Options::stick_to_bottom`]).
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
/// (see [`Options::stick_to_bottom`]).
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

/// mutate style for global context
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

    fn test_theme() -> Theme {
        crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light
    }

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
                render(
                    ui,
                    "floating-bar",
                    ScrollAxes::Vertical,
                    |ui| {
                        widths.1 = ui.available_width();
                        ui.allocate_space(egui::vec2(10.0, 1500.0));
                    },
                    Style::new(&test_theme()).auto_shrink([false, false]),
                    Default::default(),
                );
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
                    render(
                        ui,
                        "padded-viewport",
                        ScrollAxes::Vertical,
                        |ui| {
                            content_origin = ui.next_widget_position();
                            ui.allocate_space(egui::vec2(120.0, 1500.0));
                        },
                        Style::new(&test_theme())
                            .auto_shrink([false, false])
                            .padding(egui::Margin::same(24)),
                        Default::default(),
                    );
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
                let response = render(
                    ui,
                    "following",
                    ScrollAxes::Vertical,
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for _ in 0..rows {
                            let (rect, _) =
                                ui.allocate_exact_size(egui::vec2(100.0, 30.0), Sense::hover());
                            drawn.push(rect);
                        }
                    },
                    Style::new(&test_theme())
                        .max_height(200.0)
                        .auto_shrink([false, false]),
                    Options::default().stick_to_bottom(true),
                );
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
                    render(
                        ui,
                        "nested-height",
                        ScrollAxes::Both,
                        |ui| {
                            ui.allocate_space(egui::vec2(200.0, 600.0));
                        },
                        Style::new(&test_theme())
                            .min_height(180.0)
                            .max_height(180.0)
                            .auto_shrink([false, false]),
                        Default::default(),
                    );
                });
                assert!((response.response.rect.height() - 180.0).abs() < 1.0);
            });
        })
        .textures_delta
        .clear();
    }
}
