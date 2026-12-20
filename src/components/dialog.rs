//! A centered modal dialog that blocks interaction with the background.
use egui::{Context, Ui};

use super::modal::{ModalHeaderStyle, ModalResponse, Parts, Slot, modal_methods};
use crate::theme::Theme;

/// How a [`Dialog`] looks. Start from [`DialogStyle::builder`].
#[derive(Clone, Debug, PartialEq)]
pub struct DialogStyle {
    pub frame: egui::Frame,
    pub backdrop_color: egui::Color32,
    /// The header drawn for [`Dialog::title`].
    pub header: ModalHeaderStyle,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    DialogStyle => DialogStyleBuilder {
    }
    |theme, b| DialogStyle::of(theme)
}

impl DialogStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        // A card with a soft shadow over a light scrim, like shadcn/ui's dialog.
        let card_frame = super::utils::card_frame(theme, crate::theme::CardSize::Md);
        Self {
            frame: card_frame.shadow(super::utils::dialog_shadow()),
            backdrop_color: egui::Color32::from_black_alpha(48),
            header: ModalHeaderStyle::of(theme),
        }
    }
}

/// A centered modal, like [`egui::Modal`] with a header, a scrolling body and a footer.
///
/// ```ignore
/// Dialog::new(egui::Id::unique("delete"))
///     .open(&mut open)
///     .title("Delete file?")
///     .footer(|ui| { ui.add(Button::new("Delete")); })
///     .show(ctx, |ui| ui.label("This can't be undone."));
/// ```
///
/// Focus moves to the first control when the dialog opens, Tab and Shift+Tab
/// wrap inside it, and focus returns to the opener once it is no longer shown.
#[must_use = "call .show(ctx, |ui| ..) to draw the dialog"]
pub struct Dialog<'a> {
    id: egui::Id,
    style: Option<DialogStyle>,
    width: f32,
    height: f32,
    parts: Parts<'a>,
}

impl<'a> Dialog<'a> {
    /// `id` must be unique and stable, as for [`egui::Modal::new`].
    pub fn new(id: egui::Id) -> Self {
        Self {
            id,
            style: None,
            width: 400.0,
            height: 0.0,
            parts: Parts::default(),
        }
    }

    pub fn style(mut self, style: DialogStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Width of the content. Defaults to 400; zero fits the content.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Height of the content. Defaults to zero, which fits the content up to the screen.
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    modal_methods!('a);

    /// Draws the dialog with `body` between header and footer. Returns `None` while closed.
    pub fn show<R>(
        mut self,
        ctx: &Context,
        body: impl FnOnce(&mut Ui) -> R,
    ) -> Option<ModalResponse<R>> {
        if self.parts.open.as_deref() == Some(&false) {
            return None;
        }
        let style = self
            .style
            .take()
            .unwrap_or_else(|| crate::theme::with_ctx(ctx, DialogStyle::of));
        let id = self.id;
        let header = self.parts.take_header(style.header.clone());
        let footer = self.parts.footer.take();
        // Without a fixed height the dialog grows with its content up to the screen,
        // keeping this gap above and below.
        const SCREEN_GAP: f32 = 24.0;
        let fixed_height = self.height > 0.0;
        let max_height = if fixed_height {
            self.height
        } else {
            ctx.content_rect().height() - style.frame.total_margin().sum().y - 2.0 * SCREEN_GAP
        }
        .max(0.0);
        let (width, height) = (self.width, self.height);
        let aria_label = self.parts.aria_label.as_deref();
        super::modal_focus::begin(ctx, id);
        let modal = egui::Modal::new(id)
            .frame(style.frame)
            .backdrop_color(style.backdrop_color)
            .show(ctx, |ui| {
                if width > 0.0 {
                    ui.set_width(width);
                }
                if fixed_height {
                    ui.set_height(height);
                }
                super::modal_focus::dialog_scope(ui, aria_label, |ui| {
                    ui.vertical(|ui| {
                        render_sections(
                            ui,
                            id,
                            [header, footer],
                            body,
                            max_height,
                            (width > 0.0, fixed_height),
                        )
                    })
                    .inner
                })
            });
        super::modal_focus::end(ctx, id);
        let close_reason = super::modal::close_reason(
            ctx,
            &modal,
            modal.inner.1,
            self.parts.close_on_escape,
            self.parts.close_on_backdrop,
        );
        self.parts.close(close_reason);
        Some(ModalResponse {
            inner: modal.inner.0,
            response: modal.response,
            close_reason,
        })
    }
}

/// Header, then the body in a vertical scroll area, then the footer. The body
/// gets the height left by the other two (measured on the previous pass), so
/// only it scrolls; with a fixed height it fills that space, keeping the footer
/// at the bottom.
/// `fixed` says whether the width and height are fixed.
fn render_sections<R>(
    ui: &mut Ui,
    id: egui::Id,
    [header, footer]: [Option<Slot<'_>>; 2],
    body: impl FnOnce(&mut Ui) -> R,
    max_height: f32,
    fixed: (bool, bool),
) -> R {
    let (fixed_width, fixed_height) = fixed;
    let top = ui.min_rect().top();
    if let Some(header) = header {
        ui.scope_builder(egui::UiBuilder::new().id_salt("header"), header);
    }
    let footer_height_id = id.with("footer-height");
    let footer_height = ui
        .data(|data| data.get_temp::<f32>(footer_height_id))
        .unwrap_or(0.0);
    let spacing = ui.spacing().item_spacing.y;
    let used = ui.cursor().top() - top;
    let footer_space = if footer.is_some() {
        FOOTER_GAP + footer_height + spacing
    } else {
        0.0
    };
    let height = (max_height - used - footer_space).max(0.0);
    // This crate's scroll area, so the scrollbar matches the other components.
    let inner = super::scroll_area::ScrollArea::vertical()
        .id_salt("body")
        .max_height(height)
        .min_height(if fixed_height { height } else { 0.0 })
        .auto_shrink([!fixed_width, !fixed_height])
        .show(ui, body)
        .inner;
    if let Some(footer) = footer {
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
    inner
}

/// Extra room between the body and the footer's actions, as under the header.
const FOOTER_GAP: f32 = 8.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{button, modal::CloseReason};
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
                    let opener = ui.add(button::Button::new("Open"));
                    if focus_opener {
                        opener.request_focus();
                    }
                    *open |= opener.clicked();
                    names.insert(opener.id, "opener");
                    let behind = ui.add(button::Button::new("Behind"));
                    names.insert(behind.id, "behind");
                    Dialog::new(egui::Id::unique("focus"))
                        .open(open)
                        .style(DialogStyle::of(&theme))
                        .show(ui.ctx(), |ui| {
                            for name in ["first", "last"] {
                                names.insert(ui.add(button::Button::new(name)).id, name);
                            }
                        });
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
        // the dialog's rect.
        let run = |ctx: &egui::Context, open: bool, events: Vec<Event>, enabled: bool| {
            let mut reason = None;
            let mut rect = egui::Rect::NOTHING;
            ctx.run_ui(
                RawInput {
                    events,
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| {
                    let mut still_open = open;
                    let r = Dialog::new(egui::Id::unique("close"))
                        .open(&mut still_open)
                        .style(DialogStyle::of(&theme))
                        .title("Title")
                        .close_on_escape(enabled)
                        .close_on_backdrop(enabled)
                        .show(ui.ctx(), |ui| {
                            if ui.button("Cancel").clicked() {
                                ui.close();
                            }
                        });
                    match r {
                        Some(r) => {
                            reason = r.close_reason;
                            rect = r.response.rect;
                            assert_eq!(still_open, reason.is_none());
                        }
                        None => assert!(!open),
                    }
                },
            )
            .textures_delta
            .clear();
            (reason, rect)
        };
        let ctx = egui::Context::default();
        assert_eq!(run(&ctx, false, vec![], true).0, None);
        run(&ctx, true, vec![], true);
        let (_, dialog) = run(&ctx, true, vec![], true);
        // The close button sits at the right end of the header row.
        let margin = DialogStyle::of(&theme).frame.inner_margin;
        let button = egui::pos2(
            dialog.right() - f32::from(margin.right) - 8.0,
            dialog.top() + f32::from(margin.top) + 12.0,
        );
        run(&ctx, true, click(button, true), true);
        let (reason, _) = run(&ctx, true, click(button, false), true);
        assert_eq!(reason, Some(CloseReason::CloseButton));

        for enabled in [false, true] {
            let ctx = egui::Context::default();
            run(&ctx, true, vec![], enabled);
            run(&ctx, true, vec![], enabled);
            let escape = Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            let (reason, _) = run(&ctx, true, vec![escape], enabled);
            assert_eq!(reason, enabled.then_some(CloseReason::Escape));
            let corner = egui::pos2(10.0, 10.0);
            run(&ctx, true, click(corner, true), enabled);
            let (reason, _) = run(&ctx, true, click(corner, false), enabled);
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
        let layout = |height: f32, rows: usize| {
            let ctx = egui::Context::default();
            let rects = std::cell::Cell::new([egui::Rect::NOTHING; 3]);
            for _ in 0..3 {
                ctx.run_ui(
                    RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ui| {
                        Dialog::new(egui::Id::unique("layout"))
                            .style(DialogStyle::of(&theme))
                            .height(height)
                            .header(|ui| {
                                let mut r = rects.get();
                                r[0] = ui.label("Title").rect;
                                rects.set(r);
                            })
                            .footer(|ui| {
                                let mut r = rects.get();
                                r[2] = ui.button("Save").rect;
                                rects.set(r);
                            })
                            .show(ui.ctx(), |ui| {
                                let mut r = rects.get();
                                r[1] = ui.clip_rect();
                                rects.set(r);
                                for _ in 0..rows {
                                    ui.label("Row");
                                }
                            });
                    },
                )
                .textures_delta
                .clear();
            }
            rects.get()
        };
        let [header, body, footer] = layout(0.0, 200);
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

        let [_, body, footer] = layout(0.0, 2);
        assert!(
            footer.top() - body.top() < 120.0,
            "a short dialog fits its content"
        );

        let [header, _, footer] = layout(400.0, 2);
        assert!(
            footer.bottom() - header.top() > 360.0,
            "with a fixed height the footer sits at the bottom"
        );
    }
}
