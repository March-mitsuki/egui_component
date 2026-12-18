//! A theme-driven slider. Numeric text entry is deliberately left to TextEdit.
use crate::theme::Theme;
use egui::{Color32, Response, Sense, Ui, WidgetInfo};
use std::ops::RangeInclusive;

#[derive(Clone)]
pub struct Style {
    pub width: f32,
    pub height: f32,
    pub track_height: f32,
    pub thumb_radius: f32,
    pub track_color: Color32,
    pub fill_color: Color32,
    /// The thumb's fill.
    pub thumb_color: Color32,
    /// The ring around the thumb.
    pub thumb_stroke: egui::Stroke,
    pub focus_ring: crate::theme::FocusRing,
}
impl Style {
    pub fn new(theme: &Theme) -> Self {
        Self {
            width: 160.0,
            height: 32.0,
            track_height: 4.0,
            thumb_radius: 7.0,
            track_color: theme.colors.gray.l1,
            fill_color: theme.colors.primary.l6,
            // A light knob ringed in the fill color, like shadcn/ui's.
            thumb_color: theme.colors.bg.base,
            thumb_stroke: egui::Stroke::new(1.5, theme.colors.primary.l6),
            focus_ring: theme.focus_ring,
        }
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}
/// Supports dragging, track clicks, arrow keys, Home, End.
/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    pub disabled: bool,
    /// Keyboard increment. None uses one hundredth of the range.
    pub step: Option<f32>,
    /// Screen-reader name, like `aria-label`; never drawn. `None` (default) leaves the
    /// name to a [`field`](super::field) label, if any.
    pub aria_label: Option<&'a str>,
}
impl<'a> Options<'a> {
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }

    /// Name the slider for screen readers when no visible label names it, e.g.
    /// "Volume".
    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }
}

pub fn render(
    ui: &mut Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    style: Style,
    options: Options<'_>,
) -> Response {
    let enabled = ui.is_enabled() && !options.disabled;
    let (rect, mut response) = ui.allocate_exact_size(
        egui::vec2(
            style.width.min(ui.available_width()).max(20.0),
            style.height,
        ),
        if enabled {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        },
    );
    let (lo, hi) = (*range.start(), *range.end());
    if !lo.is_finite() || !hi.is_finite() || hi <= lo {
        return response;
    }
    let before = *value;
    if !value.is_finite() {
        *value = lo;
    }
    *value = value.clamp(lo, hi);
    let x0 = rect.left() + style.thumb_radius;
    let x1 = (rect.right() - style.thumb_radius).max(x0 + 1.0);
    if enabled {
        if (response.clicked() || response.dragged())
            && let Some(pos) = response.interact_pointer_pos()
        {
            *value = lo + ((pos.x - x0) / (x1 - x0)).clamp(0.0, 1.0) * (hi - lo);
            response.request_focus();
        }
        super::focus::lock_arrows(ui, &response);
        if response.has_focus() {
            let step = options
                .step
                .filter(|s| s.is_finite() && *s > 0.0)
                .unwrap_or((hi - lo) / 100.0);
            ui.input_mut(|input| {
                if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)
                    || input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)
                {
                    *value += step;
                }
                if input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)
                    || input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                {
                    *value -= step;
                }
                if input.consume_key(egui::Modifiers::NONE, egui::Key::Home) {
                    *value = lo;
                }
                if input.consume_key(egui::Modifiers::NONE, egui::Key::End) {
                    *value = hi;
                }
            });
        }
    }
    *value = value.clamp(lo, hi);
    if *value != before {
        response.mark_changed();
    }
    response.widget_info(|| {
        WidgetInfo::slider(
            enabled,
            *value as f64,
            options.aria_label.unwrap_or_default(),
        )
    });
    let step = options.step.filter(|s| s.is_finite() && *s > 0.0);
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_min_numeric_value(lo as f64);
        node.set_max_numeric_value(hi as f64);
        if let Some(step) = step {
            node.set_numeric_value_step(step as f64);
        }
    });
    // No Context visuals are read: colors come exclusively from Style.
    let fade = |c: Color32| if enabled { c } else { c.gamma_multiply(0.4) };
    let center = egui::pos2(x0 + (*value - lo) / (hi - lo) * (x1 - x0), rect.center().y);
    // The track spans the full width, like `progress`, so the two line up in a column.
    // The thumb's center still travels between `x0` and `x1`, so the thumb stays
    // inside the rect and hides the track's rounded ends at either extreme.
    let track = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.center().y - style.track_height / 2.0),
        egui::pos2(rect.right(), rect.center().y + style.track_height / 2.0),
    );
    let track_radius = style.track_height / 2.0;
    ui.painter()
        .rect_filled(track, track_radius, fade(style.track_color));
    ui.painter().rect_filled(
        egui::Rect::from_min_max(track.min, egui::pos2(center.x, track.max.y)),
        track_radius,
        fade(style.fill_color),
    );
    let hovered = enabled && (response.hovered() || response.dragged());
    let halo = ui
        .ctx()
        .animate_bool_with_time(response.id.with("halo"), hovered, 0.15);
    if halo > 0.0 {
        ui.painter().circle_filled(
            center,
            style.thumb_radius + 4.0 * halo,
            style.thumb_stroke.color.gamma_multiply(0.2 * halo),
        );
    }
    ui.painter().circle(
        center,
        style.thumb_radius,
        fade(style.thumb_color),
        egui::Stroke::new(style.thumb_stroke.width, fade(style.thumb_stroke.color)),
    );
    super::focus::circle(ui, &response, center, style.thumb_radius, style.focus_ring);
    response.on_hover_cursor(if enabled {
        egui::CursorIcon::PointingHand
    } else {
        egui::CursorIcon::Default
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pointer_keyboard_and_disabled_slider() {
        let ctx = egui::Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let mut value = 0.0;
        let mut run = |events: Vec<egui::Event>, disabled: bool, focus: bool| {
            let mut rect = egui::Rect::NOTHING;
            ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let r = render(
                        ui,
                        &mut value,
                        -10.0..=10.0,
                        Style::new(&theme).width(200.0),
                        Options::default().step(1.0).disabled(disabled),
                    );
                    rect = r.rect;
                    if focus {
                        r.request_focus();
                    }
                },
            )
            .textures_delta
            .clear();
            (value, rect)
        };
        let (_, rect) = run(vec![], false, false);
        let pos = rect.right_center() - egui::vec2(7.0, 0.0);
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
        assert_eq!(run(vec![], false, true).0, 10.0);
        let key = |key, pressed| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Default::default(),
        };
        assert_eq!(
            run(vec![key(egui::Key::ArrowLeft, true)], false, false).0,
            9.0
        );
        run(vec![key(egui::Key::ArrowLeft, false)], false, false);
        assert_eq!(run(vec![key(egui::Key::Home, true)], false, false).0, -10.0);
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
        assert_eq!(run(vec![], true, false).0, -10.0);
    }
}
