//! A themed, keyboard-accessible disclosure with optional controlled open state.
use super::focus;
use crate::{font::FontWeight, theme::Theme};
use egui::{
    CollapsingResponse, Color32, RichText, Shape, Stroke, TextStyle, TextWrapMode, Ui, WidgetText,
};

/// How an [`Accordion`] looks. Start from [`AccordionStyle::builder`] and change fields.
#[derive(Clone, Debug, PartialEq)]
pub struct AccordionStyle {
    pub focus_ring: crate::theme::FocusRing,
    pub fill: Color32,
    pub hover_fill: Color32,
    pub text_color: Color32,
    /// The title's font; the theme's medium text size, `Medium` weight. Its family is
    /// also the body's.
    pub font: crate::font::Font,
    pub stroke: Stroke,
    pub corner_radius: egui::CornerRadius,
    /// Vertical padding on each side of the title. Negative values are treated as zero.
    pub header_padding_y: i8,
    /// Left indent of the body when the guide is shown. Negative values are treated as zero.
    pub body_indent: i8,
    /// Draws a vertical guide beside the expanded body.
    pub show_body_guide: bool,
}
style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    AccordionStyle => AccordionStyleBuilder {
        ~ /// The font to draw with, as [`set_default`](crate::font::set_default) names
        /// one; the default fonts unless set.
        font_family: std::borrow::Cow<'static, str>,
    }
    |theme, b| {
        let mut style = AccordionStyle::of(theme);
        style.font.family = b.font_family;
        style
    }
}

impl AccordionStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            focus_ring: theme.focus_ring,
            fill: Color32::TRANSPARENT,
            hover_fill: Color32::TRANSPARENT,
            text_color: theme.colors.fg.base,
            font: crate::font::Font::new(theme.text_size.md, FontWeight::Medium),
            stroke: Stroke::NONE,
            corner_radius: egui::CornerRadius::same(theme.corner_radius.md as u8),
            header_padding_y: 10,
            body_indent: 12,
            show_body_guide: false,
        }
    }
}

/// A disclosure with a full-width header, like egui's [`egui::CollapsingHeader`].
///
/// ```ignore
/// Accordion::new("Shipping")
///     .description("Delivery takes 3 to 5 days.")
///     .show(ui, |ui| ui.label("Details"));
/// ```
///
/// Plain titles use the component's medium-weight font. Pass [`RichText`] to customize the title.
/// Disable it with [`Ui::add_enabled_ui`].
#[must_use = "call .show(ui, |ui| ..) to draw the accordion"]
pub struct Accordion<'a> {
    title: WidgetText,
    id_salt: Option<egui::IdSalt>,
    style: Option<AccordionStyle>,
    description: Option<String>,
    default_open: bool,
    open: Option<&'a mut bool>,
}

impl<'a> Accordion<'a> {
    /// Like `CollapsingHeader::new`, the title also salts the id unless [`Self::id_salt`] is set.
    pub fn new(title: impl Into<WidgetText>) -> Self {
        Self {
            title: title.into(),
            id_salt: None,
            style: None,
            description: None,
            default_open: false,
            open: None,
        }
    }

    /// Tells apart accordions that share a title.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(id_salt));
        self
    }

    pub fn style(mut self, style: AccordionStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Secondary text above the body.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Whether an accordion without [`Self::open`] starts expanded. Defaults to `false`.
    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    /// Keeps the open state in `open`, so a group can keep one item open at a time.
    /// Clicking the header flips it. Without it, egui keeps each item's state.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> CollapsingResponse<R> {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| AccordionStyle::builder().build(ui));
        render(
            ui,
            self.id_salt,
            self.title,
            self.open,
            body,
            style,
            self.description.as_deref(),
            self.default_open,
        )
    }
}

#[allow(clippy::too_many_arguments)]
fn render<R>(
    ui: &mut Ui,
    id_salt: Option<egui::IdSalt>,
    title: WidgetText,
    open: Option<&mut bool>,
    body: impl FnOnce(&mut Ui) -> R,
    style: AccordionStyle,
    description: Option<&str>,
    default_open: bool,
) -> CollapsingResponse<R> {
    ui.scope(|ui| {
        let family = crate::font::egui_family(
            ui.ctx(),
            style.font.family.as_deref(),
            FontWeight::Regular,
            false,
        );
        for (text_style, font) in &mut ui.style_mut().text_styles {
            if *text_style != egui::TextStyle::Monospace {
                font.family = family.clone();
            }
        }
        let visuals = &mut ui.style_mut().visuals;
        visuals.override_text_color = Some(style.text_color);
        visuals.collapsing_header_frame = true;
        visuals.widgets.inactive.weak_bg_fill = style.fill;
        visuals.widgets.hovered.weak_bg_fill = style.hover_fill;
        visuals.widgets.active.weak_bg_fill = style.hover_fill;
        visuals.widgets.inactive.bg_stroke = style.stroke;
        for widget in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            widget.corner_radius = style.corner_radius;
            widget.bg_stroke = style.stroke;
        }
        let body_spacing = ui.spacing().clone();
        let header_spacing = ui.spacing_mut();
        header_spacing.indent = 0.0;
        header_spacing.item_spacing.y = 0.0;
        header_spacing.button_padding.y = f32::from(style.header_padding_y.max(0));
        let (title, underline_color) = match title {
            WidgetText::Text(text) => {
                let font = style.font.font_id(ui.ctx());
                (RichText::new(text).font(font).into(), style.text_color)
            }
            WidgetText::RichText(ref text) => {
                let color = text.color_override().unwrap_or(style.text_color);
                (title, color)
            }
            _ => (title, style.text_color),
        };
        let title = title.into_galley(
            ui,
            Some(TextWrapMode::Wrap),
            (ui.available_width() - 28.0).max(0.0),
            TextStyle::Button,
        );
        let mut header = egui::CollapsingHeader::new(title.clone())
            .default_open(default_open)
            .show_background(true)
            .icon(move |ui, openness, response| {
                // With zero header indent, egui centers the icon slot at the title's left edge.
                let title_anchor = response.rect.center();
                if response.enabled() && response.hovered() {
                    let title_top = title_anchor - egui::vec2(0.0, title.size().y / 2.0);
                    for row in &title.rows {
                        let rect = row
                            .rect_without_leading_space()
                            .translate(title_top.to_vec2());
                        if rect.width() > 0.0 {
                            let y = rect.bottom() - 1.0;
                            ui.painter().hline(
                                rect.x_range(),
                                y,
                                Stroke::new(1.0, underline_color),
                            );
                        }
                    }
                }

                let center = egui::pos2(ui.max_rect().right() - 14.0, title_anchor.y);
                let rotation = egui::emath::Rot2::from_angle(std::f32::consts::PI * openness);
                let color = ui.style().interact(response).fg_stroke.color;
                let points = [
                    egui::vec2(-4.0, -2.0),
                    egui::vec2(0.0, 2.0),
                    egui::vec2(4.0, -2.0),
                ];
                ui.painter().add(Shape::line(
                    points.map(|point| center + rotation * point).to_vec(),
                    Stroke::new(1.5, color),
                ));
            });
        if let Some(id_salt) = id_salt {
            header = header.id_salt(id_salt);
        }
        if let Some(value) = open.as_deref() {
            header = header.open(Some(*value));
        }
        let response = header.show_unindented(ui, |ui| {
            *ui.spacing_mut() = body_spacing;
            let frame = egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: if style.show_body_guide {
                        style.body_indent.max(0)
                    } else {
                        0
                    },
                    ..egui::Margin::ZERO
                })
                .show(ui, |ui| {
                    if let Some(description) = description {
                        ui.label(description);
                        ui.add_space(8.0);
                    }
                    body(ui)
                });
            if style.show_body_guide {
                let stroke = Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color);
                let start = frame.response.rect.left_top() + egui::vec2(0.5, 0.0);
                let end = egui::pos2(start.x, frame.response.rect.bottom());
                ui.painter().line_segment([start, end], stroke);
            }
            frame.inner
        });
        if let Some(open) = open
            && response.header_response.clicked()
        {
            *open = !*open;
            ui.ctx().request_repaint();
        }
        focus::ring(
            ui,
            &response.header_response,
            response.header_response.rect,
            style.corner_radius,
            style.focus_ring,
        );
        response
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whole_header_and_keyboard_toggle_controlled_state_but_disabled_does_not() {
        let ctx = egui::Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let mut open = false;
        let mut header = egui::Rect::NOTHING;
        let mut run = |events: Vec<egui::Event>, disabled: bool, focus: bool| {
            ctx.run_ui(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400.0, 300.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    let r = ui
                        .add_enabled_ui(!disabled, |ui| {
                            Accordion::new("Details")
                                .open(&mut open)
                                .style(AccordionStyle::of(&theme))
                                .show(ui, |ui| {
                                    ui.label("Body");
                                })
                        })
                        .inner;
                    header = r.header_response.rect;
                    if focus {
                        r.header_response.request_focus();
                    }
                },
            )
            .textures_delta
            .clear();
            (open, header)
        };
        let (_, header) = run(vec![], false, false);
        assert!(header.width() > 350.0);
        let pos = header.right_center() - egui::vec2(8.0, 0.0);
        for pressed in [true, false] {
            run(
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
                false,
                false,
            );
        }
        assert!(run(vec![], false, true).0);
        let key = |pressed| egui::Event::Key {
            key: egui::Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        run(vec![key(true)], false, false);
        assert!(!run(vec![key(false)], false, false).0);
        for pressed in [true, false] {
            run(
                vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
                true,
                false,
            );
        }
        assert!(!run(vec![], true, false).0);
    }
}
