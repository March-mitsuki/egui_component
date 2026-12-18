use egui::{Context, Ui};
use egui_component_style_macros::FrameModifier;

use super::modal::{CloseReason, Slots};
use crate::theme::Theme;

#[derive(FrameModifier, Clone)]
pub struct Style {
    pub frame: egui::Frame,
    pub size: (f32, f32),
    pub backdrop_color: egui::Color32,
}
impl Style {
    pub fn new(theme: &Theme) -> Self {
        // A card with a soft shadow over a light scrim, like shadcn/ui's dialog.
        let card_frame = super::utils::CardFrame::new(theme, crate::theme::CardSize::Md);
        Self {
            size: (400.0, 0.0),
            frame: card_frame.frame.shadow(super::utils::dialog_shadow()),
            backdrop_color: egui::Color32::from_black_alpha(48),
        }
    }

    pub fn size(mut self, size: (f32, f32)) -> Self {
        self.size = size;
        self
    }

    pub fn backdrop_color(mut self, color: egui::Color32) -> Self {
        self.backdrop_color = color;
        self
    }
}

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// Screen-reader name of the dialog, like `aria-label`. Needed when the header is
    /// not [`render_header`](super::modal::render_header), whose title already
    /// names it (like `aria-labelledby`, which screen readers prefer).
    pub aria_label: Option<&'a str>,
    /// Request closing on Escape. Defaults to `true`.
    pub close_on_escape: bool,
    /// Request closing on a backdrop click. Defaults to `true`.
    pub close_on_backdrop: bool,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            aria_label: None,
            close_on_escape: true,
            close_on_backdrop: true,
        }
    }
}
impl<'a> Options<'a> {
    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }

    pub fn close_on_escape(mut self, value: bool) -> Self {
        self.close_on_escape = value;
        self
    }

    pub fn close_on_backdrop(mut self, value: bool) -> Self {
        self.close_on_backdrop = value;
        self
    }
}

pub struct DialogResponse<R> {
    /// Absent while closed. The builder closure is only called while shown.
    pub inner: Option<R>,
    pub response: Option<egui::Response>,
    close_reason: Option<CloseReason>,
}
impl<R> DialogResponse<R> {
    pub fn should_close(&self) -> bool {
        self.close_reason.is_some()
    }
    pub fn close_reason(&self) -> Option<CloseReason> {
        self.close_reason
    }
}

/// Shows a centered modal that blocks interaction with the background.
///
/// `id` must be stable and unique. Call it every frame with the caller-owned
/// `open` state, as for [`drawer::render`](super::drawer::render); nothing is
/// drawn while `open` is false. Close requests never change `open`: read
/// [`DialogResponse::close_reason`] to accept or veto them. The title and
/// close button come from [`render_header`](super::modal::render_header).
///
/// Focus moves to the first control when the dialog opens, Tab and Shift+Tab
/// wrap inside it, and focus returns to the opener once it is no longer shown.
pub fn render<'a, R>(
    ctx: &Context,
    id: impl std::hash::Hash + std::fmt::Debug,
    open: bool,
    renderer: impl FnOnce(&mut Slots<'a>) -> R,
    style: Style,
    options: Options<'_>,
) -> DialogResponse<R> {
    if !open {
        return DialogResponse {
            inner: None,
            response: None,
            close_reason: None,
        };
    }
    let id = egui::Id::unique(id);
    let mut slots = Slots::default();
    let inner = renderer(&mut slots);
    // Without a fixed height the dialog grows with its content up to the screen,
    // keeping this gap above and below.
    const SCREEN_GAP: f32 = 24.0;
    let fixed_height = style.size.1 > 0.0;
    let max_height = if fixed_height {
        style.size.1
    } else {
        ctx.content_rect().height() - style.frame.total_margin().sum().y - 2.0 * SCREEN_GAP
    }
    .max(0.0);
    super::modal_focus::begin(ctx, id);
    let modal = egui::Modal::new(id)
        .frame(style.frame)
        .backdrop_color(style.backdrop_color)
        .show(ctx, |ui| {
            if style.size.0 > 0.0 {
                ui.set_width(style.size.0);
            }
            if fixed_height {
                ui.set_height(style.size.1);
            }
            super::modal_focus::dialog_scope(ui, options.aria_label, |ui| {
                ui.vertical(|ui| {
                    render_slots(
                        ui,
                        id,
                        slots,
                        max_height,
                        (style.size.0 > 0.0, fixed_height),
                    )
                });
            })
        });
    super::modal_focus::end(ctx, id);
    let close_reason = super::modal::close_reason(
        ctx,
        &modal,
        modal.inner.1,
        options.close_on_escape,
        options.close_on_backdrop,
    );
    DialogResponse {
        inner: Some(inner),
        response: Some(modal.response),
        close_reason,
    }
}

/// Header, then the body in a vertical scroll area, then the footer. The body
/// gets the height left by the other two (measured on the previous pass), so
/// only it scrolls; with a fixed height it fills that space, keeping the footer
/// at the bottom.
/// `fixed` says whether the width and height are fixed.
fn render_slots(ui: &mut Ui, id: egui::Id, slots: Slots<'_>, max_height: f32, fixed: (bool, bool)) {
    let (fixed_width, fixed_height) = fixed;
    let top = ui.min_rect().top();
    if let Some(header) = slots.header {
        ui.scope_builder(egui::UiBuilder::new().id_salt("header"), header);
    }
    let footer_height_id = id.with("footer-height");
    let footer_height = ui
        .data(|data| data.get_temp::<f32>(footer_height_id))
        .unwrap_or(0.0);
    if let Some(body) = slots.body {
        let spacing = ui.spacing().item_spacing.y;
        let used = ui.cursor().top() - top;
        let footer = if slots.footer.is_some() {
            FOOTER_GAP + footer_height + spacing
        } else {
            0.0
        };
        let height = (max_height - used - footer).max(0.0);
        // This crate's scroll area, so the scrollbar matches the other components.
        super::scroll_area::render(
            ui,
            "body",
            super::scroll_area::ScrollAxes::Vertical,
            body,
            super::scroll_area::Style {
                outer_frame: egui::Frame::NONE,
                inner_frame: egui::Frame::NONE,
                max_height: Some(height),
                min_height: Some(if fixed_height { height } else { 0.0 }),
                auto_shrink: [!fixed_width, !fixed_height],
            },
            Default::default(),
        );
    }
    if let Some(footer) = slots.footer {
        ui.add_space(FOOTER_GAP);
        let measured = ui
            .scope_builder(egui::UiBuilder::new().id_salt("footer"), footer)
            .response
            .rect
            .height();
        if (measured - footer_height).abs() > 0.5 {
            ui.data_mut(|data| data.insert_temp(footer_height_id, measured));
            ui.ctx().request_discard("dialog footer height changed");
        }
    }
}

/// Extra room between the body and the footer's actions, as under the header.
const FOOTER_GAP: f32 = 8.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::button;
    use egui::{Event, Key, Modifiers, RawInput};

    #[test]
    fn focus_enters_wraps_inside_and_returns_to_opener() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let ctx = egui::Context::default();
        let key = |key, modifiers| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let mut open = false;
        let mut names = std::collections::HashMap::new();
        // Returns the name of the focused widget after this pass.
        let mut run = |events: Vec<Event>, focus_opener: bool, open: &mut bool| {
            ctx.run_ui(
                RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(800.0, 600.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let style = button::Style::new_solid_md(&theme);
                    let opener = button::render(ui, "Open", style.clone(), Default::default());
                    if focus_opener {
                        opener.request_focus();
                    }
                    *open |= opener.clicked();
                    names.insert(opener.id, "opener");
                    let behind = button::render(ui, "Behind", style.clone(), Default::default());
                    names.insert(behind.id, "behind");
                    {
                        let r = render(
                            ui.ctx(),
                            "focus",
                            *open,
                            |slots| {
                                slots.body(|ui| {
                                    for name in ["first", "last"] {
                                        names.insert(
                                            button::render(
                                                ui,
                                                name,
                                                style.clone(),
                                                Default::default(),
                                            )
                                            .id,
                                            name,
                                        );
                                    }
                                })
                            },
                            Style::new(&theme),
                            Default::default(),
                        );
                        *open &= !r.should_close();
                    }
                },
            )
            .textures_delta
            .clear();
            let focused = ctx.memory(|m| m.focused());
            focused.map_or("none", |id| names.get(&id).copied().unwrap_or("other"))
        };
        let tab = key(Key::Tab, Modifiers::NONE);
        let shift_tab = key(Key::Tab, Modifiers::SHIFT);
        let settle = |run: &mut dyn FnMut(Vec<Event>) -> &'static str| {
            let mut last = "none";
            for _ in 0..3 {
                last = run(vec![]);
            }
            last
        };
        run(vec![], true, &mut open);
        run(vec![key(Key::Enter, Modifiers::NONE)], false, &mut open);
        assert!(open);
        let mut step = |events| run(events, false, &mut open);
        assert_eq!(settle(&mut step), "first", "focus moves into the dialog");
        step(vec![tab.clone()]);
        assert_eq!(settle(&mut step), "last");
        step(vec![tab.clone()]);
        assert_eq!(settle(&mut step), "first", "Tab wraps to the first control");
        step(vec![shift_tab]);
        assert_eq!(
            settle(&mut step),
            "last",
            "Shift+Tab wraps to the last control"
        );
        step(vec![key(Key::Escape, Modifiers::NONE)]);
        assert_eq!(settle(&mut step), "opener", "focus returns to the opener");
        let _ = step;
        assert!(!open);
    }

    #[test]
    fn close_requests_report_their_reason_and_respect_options() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let click = |pos: egui::Pos2, pressed| {
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]
        };
        // Runs passes with these events and returns the last close reason and
        // the close button's rect.
        let run = |ctx: &egui::Context, open: bool, events: Vec<Event>, options: Options| {
            let mut reason = None;
            let mut close = egui::Rect::NOTHING;
            ctx.run_ui(
                RawInput {
                    events,
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| {
                    let r = render(
                        ui.ctx(),
                        "close",
                        open,
                        |slots| {
                            slots.header(|ui| {
                                crate::components::modal::render_header(
                                    ui,
                                    &theme,
                                    "Title",
                                    Default::default(),
                                );
                                close = ui.min_rect();
                            });
                            slots.body(|ui| {
                                if ui.button("Cancel").clicked() {
                                    ui.close();
                                }
                            });
                        },
                        Style::new(&theme),
                        options,
                    );
                    reason = r.close_reason();
                    if !open {
                        assert!(r.inner.is_none() && r.response.is_none());
                    }
                },
            )
            .textures_delta
            .clear();
            (reason, close)
        };
        let ctx = egui::Context::default();
        assert_eq!(run(&ctx, false, vec![], Default::default()).0, None);
        run(&ctx, true, vec![], Default::default());
        let (_, header) = run(&ctx, true, vec![], Default::default());
        // The close button sits at the right end of the header row.
        let button = egui::pos2(header.right() - 8.0, header.top() + 12.0);
        run(&ctx, true, click(button, true), Default::default());
        let (reason, _) = run(&ctx, true, click(button, false), Default::default());
        assert_eq!(reason, Some(CloseReason::CloseButton));

        for enabled in [false, true] {
            let ctx = egui::Context::default();
            let options = Options::default()
                .close_on_escape(enabled)
                .close_on_backdrop(enabled);
            run(&ctx, true, vec![], options);
            run(&ctx, true, vec![], options);
            let escape = Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            let (reason, _) = run(&ctx, true, vec![escape], options);
            assert_eq!(reason, enabled.then_some(CloseReason::Escape));
            let corner = egui::pos2(10.0, 10.0);
            run(&ctx, true, click(corner, true), options);
            let (reason, _) = run(&ctx, true, click(corner, false), options);
            assert_eq!(reason, enabled.then_some(CloseReason::Backdrop));
        }
    }

    #[test]
    fn only_the_body_scrolls_and_a_fixed_height_keeps_the_footer_at_the_bottom() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        // Returns the header, body clip and footer rects after a few passes.
        let layout = |style: Style, rows: usize| {
            let ctx = egui::Context::default();
            let rects = std::cell::Cell::new([egui::Rect::NOTHING; 3]);
            for _ in 0..3 {
                ctx.run_ui(
                    RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ui| {
                        render(
                            ui.ctx(),
                            "layout",
                            true,
                            |slots| {
                                slots.header(|ui| {
                                    let mut r = rects.get();
                                    r[0] = ui.label("Title").rect;
                                    rects.set(r);
                                });
                                slots.body(|ui| {
                                    let mut r = rects.get();
                                    r[1] = ui.clip_rect();
                                    rects.set(r);
                                    for _ in 0..rows {
                                        ui.label("Row");
                                    }
                                });
                                slots.footer(|ui| {
                                    let mut r = rects.get();
                                    r[2] = ui.button("Save").rect;
                                    rects.set(r);
                                });
                            },
                            style.clone(),
                            Default::default(),
                        );
                    },
                )
                .textures_delta
                .clear();
            }
            rects.get()
        };
        let [header, body, footer] = layout(Style::new(&theme), 200);
        assert!(
            header.bottom() <= body.top(),
            "the header stays above the body"
        );
        assert!(
            body.bottom() <= footer.top(),
            "the body scrolls above the footer"
        );
        assert!(
            footer.bottom() <= screen.bottom(),
            "the footer stays on screen"
        );

        let [_, body, footer] = layout(Style::new(&theme), 2);
        assert!(
            footer.top() - body.top() < 120.0,
            "a short dialog fits its content"
        );

        let style = Style::new(&theme).size((400.0, 400.0));
        let [header, _, footer] = layout(style, 2);
        assert!(
            footer.bottom() - header.top() > 360.0,
            "with a fixed height the footer sits at the bottom"
        );
    }
}
