//! Animated modal drawers that slide in from a side of the screen.
use super::modal::{ModalHeaderStyle, ModalResponse, Parts, modal_methods};
use crate::theme::Theme;
use egui::{Context, Id, Ui};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    Left,
    #[default]
    Right,
}

/// How a [`Drawer`] looks. Start from [`DrawerStyle::builder`].
#[derive(Clone, Debug, PartialEq)]
pub struct DrawerStyle {
    pub frame: egui::Frame,
    pub backdrop_color: egui::Color32,
    /// Duration in seconds. Zero disables animation.
    pub animation_duration: f32,
    /// The header drawn for [`Drawer::title`].
    pub header: ModalHeaderStyle,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    DrawerStyle => DrawerStyleBuilder {
    }
    |theme, b| DrawerStyle::of(theme)
}

impl DrawerStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            frame: egui::Frame::new()
                .fill(theme.colors.bg.base)
                .shadow(super::utils::dialog_shadow())
                .inner_margin(16),
            backdrop_color: egui::Color32::from_black_alpha(48),
            animation_duration: 0.2,
            header: ModalHeaderStyle::of(theme),
        }
    }
}

/// A modal panel that slides in from the left or right, with a header, a scrolling
/// body and a footer. Call it every frame, including while `open` is false, so it can
/// slide out.
///
/// ```ignore
/// Drawer::new(egui::Id::unique("filters"))
///     .open(&mut open)
///     .title("Filters")
///     .show(ctx, |ui| { /* .. */ });
/// ```
#[must_use = "call .show(ctx, |ui| ..) to draw the drawer"]
pub struct Drawer<'a> {
    id: Id,
    style: Option<DrawerStyle>,
    side: Side,
    width: f32,
    parts: Parts<'a>,
}

impl<'a> Drawer<'a> {
    /// `id` must be unique and stable, as for [`egui::Modal::new`].
    pub fn new(id: Id) -> Self {
        Self {
            id,
            style: None,
            side: Side::Right,
            width: 320.0,
            parts: Parts::default(),
        }
    }

    pub fn style(mut self, style: DrawerStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// The side it slides in from. Defaults to [`Side::Right`].
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// Total outer width, including padding. Defaults to 320.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    modal_methods!('a);

    /// Draws the drawer with `body` between header and footer. Returns `None` once it
    /// has slid out.
    pub fn show<R>(
        mut self,
        ctx: &Context,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> Option<ModalResponse<R>> {
        let open = self.parts.open.as_deref().copied().unwrap_or(true);
        let style = self
            .style
            .take()
            .unwrap_or_else(|| crate::theme::with_ctx(ctx, DrawerStyle::of));
        let (id, side, width) = (self.id, self.side, self.width);
        let animation_id = id.with("animation");
        let initialized = ctx.data_mut(|data| {
            let initialized = data.get_temp::<bool>(animation_id).unwrap_or(false);
            data.insert_temp(animation_id, true);
            initialized
        });
        if !initialized {
            ctx.animate_bool_with_time(animation_id, false, 0.0);
        }
        let progress =
            ctx.animate_bool_with_time(animation_id, open, style.animation_duration.max(0.0));
        if !open && progress <= 0.0 {
            return None;
        }
        let header = self.parts.take_header(style.header.clone());
        let footer = self.parts.footer.take();
        let aria_label = self.parts.aria_label.as_deref();
        let eased = egui::emath::easing::cubic_out(progress);
        let screen = ctx.content_rect();
        let width = width.max(0.0).min(screen.width());
        let x = match side {
            Side::Right => screen.right() - width * eased,
            Side::Left => screen.left() - width * (1.0 - eased),
        };
        let area = egui::Area::new(id)
            .kind(egui::UiKind::Modal)
            .order(egui::Order::Foreground)
            .sense(egui::Sense::hover())
            .fixed_pos(egui::pos2(x, screen.top()))
            .constrain(false)
            .fade_in(false);
        // Focus enters on open, wraps inside, and returns to the opener on close
        // (as soon as `open` is false, without waiting for the exit animation).
        if open {
            super::modal_focus::begin(ctx, id);
        }
        let modal = egui::Modal::new(id)
            .area(area)
            .frame(egui::Frame::NONE)
            .backdrop_color(style.backdrop_color.gamma_multiply(eased))
            .show(ctx, |ui| {
                super::modal_focus::dialog_scope(ui, aria_label, |ui| {
                    ui.set_clip_rect(screen);
                    ui.set_width(width);
                    ui.set_height(screen.height());
                    let outer = egui::Rect::from_min_size(
                        egui::pos2(x, screen.top()),
                        egui::vec2(width, screen.height()),
                    );
                    let rect = outer - style.frame.total_margin();
                    ui.painter().add(style.frame.paint(rect));
                    let mut content =
                        ui.new_child(egui::UiBuilder::new().id_salt("content").max_rect(rect));
                    content.set_clip_rect(rect.intersect(screen));
                    // Measure footer from the bottom, reserving its actual height for the body.
                    let mut bottom = rect.bottom();
                    if let Some(footer) = footer {
                        let mut footer_ui = content.new_child(
                            egui::UiBuilder::new()
                                .id_salt("footer")
                                .max_rect(rect)
                                .layout(egui::Layout::bottom_up(egui::Align::Min)),
                        );
                        // Give horizontal action layouts a content-sized row instead of
                        // the entire panel height (which would center them vertically).
                        let height_id = id.with("footer-height");
                        let height = ctx
                            .data_mut(|data| data.get_temp::<f32>(height_id))
                            .unwrap_or(footer_ui.spacing().interact_size.y);
                        let row = footer_ui.allocate_ui_with_layout(
                            egui::vec2(rect.width(), height),
                            egui::Layout::top_down(egui::Align::Min),
                            footer,
                        );
                        let measured = row.response.rect.height();
                        if (measured - height).abs() > 0.5 {
                            ctx.data_mut(|data| data.insert_temp(height_id, measured));
                            ctx.request_discard("drawer footer height changed");
                        }
                        bottom = footer_ui.min_rect().top() - content.spacing().item_spacing.y;
                    }
                    if let Some(header) = header {
                        content.scope_builder(egui::UiBuilder::new().id_salt("header"), header);
                    }
                    let body_rect = egui::Rect::from_min_max(
                        content.cursor().min,
                        egui::pos2(rect.right(), bottom.max(content.cursor().top())),
                    );
                    content
                        .scope_builder(
                            egui::UiBuilder::new().id_salt("body").max_rect(body_rect),
                            |ui| {
                                ui.set_clip_rect(body_rect.intersect(screen));
                                // This crate's scroll area, so the scrollbar matches the
                                // rest of the components.
                                super::scroll_area::ScrollArea::vertical()
                                    .id_salt("drawer_body")
                                    .max_height(body_rect.height())
                                    .auto_shrink([false, false])
                                    .show(ui, body)
                                    .inner
                            },
                        )
                        .inner
                })
            });
        if open {
            super::modal_focus::end(ctx, id);
        }
        let close_reason = if open {
            super::modal::close_reason(
                ctx,
                &modal,
                modal.inner.1,
                self.parts.close_on_escape,
                self.parts.close_on_backdrop,
            )
        } else {
            None
        };
        self.parts.close(close_reason);
        Some(ModalResponse {
            inner: modal.inner.0,
            response: modal.response,
            close_reason,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::modal::CloseReason;
    use std::cell::Cell;

    /// The theme's look without animation.
    fn still(theme: &Theme) -> DrawerStyle {
        DrawerStyle {
            animation_duration: 0.0,
            ..DrawerStyle::of(theme)
        }
    }

    fn frame(ctx: &Context, time: f64, mut run: impl FnMut(&Context)) {
        ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                time: Some(time),
                ..Default::default()
            },
            |ui| run(ui.ctx()),
        )
        .textures_delta
        .clear();
    }

    #[test]
    fn slots_reserve_footer_and_body_scrolls_inside_panel() {
        let ctx = Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let header = Cell::new(egui::Rect::NOTHING);
        let body = Cell::new(egui::Rect::NOTHING);
        let footer = Cell::new(egui::Rect::NOTHING);
        for n in 0..3 {
            frame(&ctx, n as f64 / 60.0, |ctx| {
                Drawer::new(Id::unique("layout"))
                    .style(still(&theme))
                    .header(|ui| {
                        header.set(ui.label("Title").rect);
                    })
                    .footer(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            footer.set(ui.add(super::super::button::Button::new("Save")).rect);
                            ui.button("Cancel").on_hover_text("Cancel");
                        });
                    })
                    .show(ctx, |ui| {
                        body.set(ui.clip_rect());
                        for _ in 0..100 {
                            ui.label("Long content");
                        }
                    });
            });
        }
        assert!(header.get().left() >= 480.0);
        assert!(header.get().bottom() <= body.get().top());
        assert!(body.get().bottom() <= footer.get().top());
        assert!(footer.get().bottom() <= 584.0);
        assert!(footer.get().top() > 548.0);
    }

    #[test]
    fn exit_stays_visible_then_stops_and_can_reverse() {
        let ctx = Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let visible = Cell::new(false);
        let x = Cell::new(0.0);
        for n in 0..20 {
            frame(&ctx, n as f64 / 60.0, |ctx| {
                Drawer::new(Id::unique("animation"))
                    .open(&mut true)
                    .style(DrawerStyle::of(&theme))
                    .show(ctx, |ui| {
                        x.set(ui.max_rect().left());
                    });
            });
        }
        let open_x = x.get();
        frame(&ctx, 20.0 / 60.0, |ctx| {
            let r = Drawer::new(Id::unique("animation"))
                .open(&mut false)
                .style(DrawerStyle::of(&theme))
                .show(ctx, |_| ());
            visible.set(r.is_some());
        });
        assert!(visible.get(), "exit should still be drawn");
        frame(&ctx, 21.0 / 60.0, |ctx| {
            Drawer::new(Id::unique("animation"))
                .open(&mut true)
                .style(DrawerStyle::of(&theme))
                .show(ctx, |ui| {
                    x.set(ui.max_rect().left());
                });
        });
        assert!((x.get() - open_x).abs() < 2.0);
        for n in 22..50 {
            frame(&ctx, n as f64 / 60.0, |ctx| {
                let r = Drawer::new(Id::unique("animation"))
                    .open(&mut false)
                    .style(DrawerStyle::of(&theme))
                    .show(ctx, |_| ());
                visible.set(r.is_some());
            });
        }
        assert!(!visible.get());
    }

    #[test]
    fn content_can_request_close_and_open_follows() {
        let ctx = Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let reason = Cell::new(None);
        for n in 0..3 {
            frame(&ctx, n as f64 / 60.0, |ctx| {
                let mut open = true;
                let r = Drawer::new(Id::unique("close"))
                    .open(&mut open)
                    .style(still(&theme))
                    .footer(|ui| {
                        ui.close();
                    })
                    .show(ctx, |_| ())
                    .expect("shown while open");
                reason.set(r.close_reason);
                assert_eq!(open, r.close_reason.is_none());
            });
        }
        assert_eq!(reason.get(), Some(CloseReason::Content));
    }
    #[test]
    fn escape_and_backdrop_respect_close_options() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        for enabled in [false, true] {
            let ctx = Context::default();
            let reason = Cell::new(None);
            for n in 0..5 {
                let events = match n {
                    2 => vec![egui::Event::Key {
                        key: egui::Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: egui::Modifiers::NONE,
                    }],
                    3 | 4 => vec![
                        egui::Event::PointerMoved(egui::pos2(100.0, 100.0)),
                        egui::Event::PointerButton {
                            pos: egui::pos2(100.0, 100.0),
                            button: egui::PointerButton::Primary,
                            pressed: n == 3,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                    _ => vec![],
                };
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(800.0, 600.0),
                        )),
                        time: Some(n as f64 / 60.0),
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        let r = Drawer::new(Id::unique("input"))
                            .style(still(&theme))
                            .close_on_escape(enabled)
                            .close_on_backdrop(enabled)
                            .show(ui.ctx(), |_| ())
                            .expect("always shown without open");
                        reason.set(r.close_reason);
                    },
                )
                .textures_delta
                .clear();
                if n == 2 {
                    assert_eq!(reason.get(), enabled.then_some(CloseReason::Escape));
                }
            }
            assert_eq!(reason.get(), enabled.then_some(CloseReason::Backdrop));
        }
    }

    #[test]
    fn focus_moves_in_on_open_and_back_to_opener_on_close() {
        use crate::components::button;
        let ctx = Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let ids = Cell::new((Id::NULL, Id::NULL));
        let run = |n: usize, open: bool, focus_opener: bool| {
            frame(&ctx, n as f64 / 60.0, |ctx| {
                let opener = egui::Area::new(Id::unique("drawer_test_background"))
                    .show(ctx, |ui| {
                        let opener = ui.add(button::Button::new("Open"));
                        if focus_opener {
                            opener.request_focus();
                        }
                        opener.id
                    })
                    .inner;
                let inside = Cell::new(ids.get().1);
                let mut open = open;
                Drawer::new(Id::unique("focus"))
                    .open(&mut open)
                    .style(still(&theme))
                    .show(ctx, |ui| {
                        inside.set(ui.add(button::Button::new("Inside")).id);
                    });
                ids.set((opener, inside.get()));
            });
            ctx.memory(|m| m.focused())
        };
        run(0, false, true);
        run(1, true, false);
        let mut focused = None;
        for n in 2..5 {
            focused = run(n, true, false);
        }
        assert_eq!(focused, Some(ids.get().1), "focus moves into the drawer");
        for n in 5..8 {
            focused = run(n, false, false);
        }
        assert_eq!(focused, Some(ids.get().0), "focus returns to the opener");
    }
}
