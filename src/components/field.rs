use egui::{CursorIcon, Frame, InnerResponse, Response, Sense, Ui};

use crate::components::text;
use crate::theme::Theme;

/// How a [`Field`] lays out its label and control.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldStyle {
    pub direction: FieldDirection,
    /// The label column's width; only used in the horizontal direction.
    pub label_width: f32,
    pub label_style: text::TextStyle,
    /// Drawn around the label and the control; `Frame::NONE` by default.
    pub frame: Frame,
}
impl FieldStyle {
    /// The theme's field: a 120 px label column beside the control, with the label in
    /// medium weight like shadcn/ui's.
    pub fn from_theme(ui: &Ui) -> Self {
        crate::theme::with_current(ui, Self::of)
    }

    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            direction: FieldDirection::Horizontal,
            label_width: 120.0,
            label_style: text::TextStyle {
                font_weight: crate::font::weight::FontWeight::Medium,
                ..text::TextStyle::of(theme, text::TextVariant::Body)
            },
            frame: Frame::NONE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldDirection {
    Horizontal,
    Vertical,
}

/// A label with its input control. Clicking the label focuses the control, like an
/// HTML `<label for>`; toggle controls such as [`Switch`](super::switch) also perform
/// their primary action (on the next pass). Screen readers read the label as the
/// control's name.
///
/// ```ignore
/// Field::new("Name").show(ui, |ui| ui.add(TextEdit::new(&mut name)));
/// ```
#[must_use = "show it with `.show(ui, |ui| ..)`"]
pub struct Field {
    label: String,
    style: Option<FieldStyle>,
}
impl Field {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            style: None,
        }
    }

    /// Defaults to [`FieldStyle::from_theme`].
    pub fn style(mut self, style: FieldStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// `add_control` must return the control's [`Response`], which comes back as the
    /// inner response.
    pub fn show(
        self,
        ui: &mut Ui,
        add_control: impl FnOnce(&mut Ui) -> Response,
    ) -> InnerResponse<Response> {
        let style = self.style.unwrap_or_else(|| FieldStyle::from_theme(ui));
        let frame = style.frame;
        let inner = frame.show(ui, |ui| draw(ui, &self.label, add_control, style));
        InnerResponse::new(
            inner.inner.inner,
            inner.inner.response.union(inner.response),
        )
    }
}

fn draw(
    ui: &mut Ui,
    label: &str,
    input_content: impl FnOnce(&mut Ui) -> Response,
    style: FieldStyle,
) -> InnerResponse<Response> {
    let label_style = style.label_style;
    let render_label = |ui: &mut Ui| {
        // Selectable text would compete with the label's click sense.
        let text = ui.add(
            text::Text::new(label)
                .style(label_style.clone())
                .selectable(false),
        );
        // `Sense::CLICK` without `FOCUSABLE`: like an HTML <label>, the label
        // reacts to clicks but is not a Tab stop.
        (
            ui.interact(text.rect, text.id.with("field_label"), Sense::CLICK),
            text.id,
        )
    };
    let body = |ui: &mut Ui, (label, text_id): (Response, egui::Id)| {
        let input = input_content(ui);
        // Like `<label for>`: screen readers announce the label as the
        // control's name.
        ui.ctx().accesskit_node_builder(input.id, |node| {
            node.push_labelled_by(text_id.accesskit_id());
        });
        let target = input.enabled() && input.sense.is_focusable();
        if target {
            label.clone().on_hover_cursor(CursorIcon::PointingHand);
            if label.clicked() {
                input.request_focus();
                super::activation::request(ui.ctx(), input.id);
            }
        }
        input
    };
    match style.direction {
        FieldDirection::Horizontal => ui.horizontal(|ui| {
            // Give the label cell its real text height so the row centers it
            // against the control; a zero-height cell grows downward from the
            // row's center and sits visibly low next to short controls.
            let text_height = text::rich_text(ui, label, &label_style)
                .into_galley(
                    ui,
                    Some(egui::TextWrapMode::Extend),
                    f32::INFINITY,
                    egui::TextStyle::Body,
                )
                .size()
                .y;
            let label = ui
                .allocate_ui(egui::Vec2::new(style.label_width, text_height), |ui| {
                    ui.set_width(style.label_width);
                    render_label(ui)
                })
                .inner;
            body(ui, label)
        }),
        FieldDirection::Vertical => ui.vertical(|ui| {
            let label = render_label(ui);
            body(ui, label)
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{components::switch, components::text_edit, theme::UiTheme};
    use egui::{Event, Modifiers, PointerButton, Pos2, RawInput};

    fn click(pos: Pos2) -> Vec<Vec<Event>> {
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        vec![
            vec![Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
            vec![],
            vec![],
        ]
    }

    #[test]
    fn label_click_focuses_input_and_toggles_switch() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let mut text = String::new();
        let mut on = false;
        let mut label_rects = (egui::Rect::NOTHING, egui::Rect::NOTHING);
        let mut text_focused = false;
        let run = |events: Vec<Event>,
                   text: &mut String,
                   on: &mut bool,
                   rects: &mut (egui::Rect, egui::Rect),
                   focused: &mut bool| {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let r = Field::new("Name")
                        .style(FieldStyle::of(&theme))
                        .show(ui, |ui| {
                            text_edit::render(
                                ui,
                                text,
                                text_edit::Style::new_outline_md(&theme),
                                Default::default(),
                            )
                        });
                    *focused = r.inner.has_focus();
                    rects.0 = r.response.rect.with_max_x(r.response.rect.left() + 20.0);
                    let r = Field::new("Notify")
                        .style(FieldStyle::of(&theme))
                        .show(ui, |ui| {
                            ui.add(switch::Switch::new(on).style(switch::SwitchStyle::of(
                                &theme,
                                crate::theme::SwitchSize::Md,
                                None,
                            )))
                        });
                    rects.1 = r.response.rect.with_max_x(r.response.rect.left() + 20.0);
                },
            )
            .textures_delta
            .clear();
        };
        run(
            vec![],
            &mut text,
            &mut on,
            &mut label_rects,
            &mut text_focused,
        );
        for events in click(label_rects.0.center()) {
            run(
                events,
                &mut text,
                &mut on,
                &mut label_rects,
                &mut text_focused,
            );
        }
        assert!(text_focused);
        assert!(!on);
        for events in click(label_rects.1.center()) {
            run(
                events,
                &mut text,
                &mut on,
                &mut label_rects,
                &mut text_focused,
            );
        }
        assert!(on);
        assert!(!text_focused);
        for events in click(label_rects.1.center()) {
            run(
                events,
                &mut text,
                &mut on,
                &mut label_rects,
                &mut text_focused,
            );
        }
        assert!(!on, "a second label click toggles back exactly once");
    }

    /// The toast renderer reads the focused widget's response, which egui treats as the
    /// widget's own interaction: after the label's click it surrendered the focus the
    /// label had just given the input.
    #[test]
    fn label_click_focus_survives_the_toast_renderer() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let mut text = String::new();
        let mut label = egui::Rect::NOTHING;
        let mut focused = false;
        let mut run = |events: Vec<Event>, label: &mut egui::Rect, focused: &mut bool| {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let r = Field::new("Name")
                        .style(FieldStyle::of(&theme))
                        .show(ui, |ui| {
                            text_edit::render(
                                ui,
                                &mut text,
                                text_edit::Style::new_outline_md(&theme),
                                Default::default(),
                            )
                        });
                    *label = r.response.rect.with_max_x(r.response.rect.left() + 20.0);
                    crate::toast::renderer(ui, &theme);
                    *focused = r.inner.has_focus();
                },
            )
            .textures_delta
            .clear();
        };
        run(vec![], &mut label, &mut focused);
        for events in click(label.center()) {
            run(events, &mut label, &mut focused);
        }
        assert!(focused);
    }

    #[test]
    fn tab_skips_labels() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let (mut first, mut second) = (String::new(), String::new());
        let mut ids = (egui::Id::NULL, egui::Id::NULL);
        for (pass, events) in [vec![], vec![]]
            .into_iter()
            .chain([vec![Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]])
            .enumerate()
        {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let a = Field::new("First")
                        .style(FieldStyle::of(&theme))
                        .show(ui, |ui| {
                            text_edit::render(
                                ui,
                                &mut first,
                                text_edit::Style::new_outline_md(&theme),
                                Default::default(),
                            )
                        });
                    let b = Field::new("Second")
                        .style(FieldStyle::of(&theme))
                        .show(ui, |ui| {
                            text_edit::render(
                                ui,
                                &mut second,
                                text_edit::Style::new_outline_md(&theme),
                                Default::default(),
                            )
                        });
                    if pass == 0 {
                        a.inner.request_focus();
                    }
                    ids = (a.inner.id, b.inner.id);
                },
            )
            .textures_delta
            .clear();
        }
        assert_eq!(ctx.memory(|m| m.focused()), Some(ids.1));
    }

    #[test]
    fn horizontal_label_is_vertically_centered_with_short_controls() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let mut on = false;
        ctx.run_ui(Default::default(), |ui| {
            let r = Field::new("Notify")
                .style(FieldStyle::of(&theme))
                .show(ui, |ui| {
                    ui.add(switch::Switch::new(&mut on).style(switch::SwitchStyle::of(
                        &theme,
                        crate::theme::SwitchSize::Md,
                        None,
                    )))
                });
            // The row is only as tall as the taller of the label line and the
            // control, and the shorter one sits at its center rather than low.
            let (row, control) = (r.response.rect, r.inner.rect);
            assert!(
                row.height() <= control.height() + 4.0,
                "row {row:?} control {control:?}"
            );
            assert!(
                (row.center().y - control.center().y).abs() <= 1.0,
                "row {row:?} control {control:?}"
            );
        })
        .textures_delta
        .clear();
    }
}
