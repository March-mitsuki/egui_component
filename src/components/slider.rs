//! A theme-driven slider. Numeric text entry is deliberately left to TextEdit.
use crate::theme::{FocusRing, Theme};
use egui::{Color32, Response, Sense, Ui, Widget, WidgetInfo};
use std::ops::RangeInclusive;

/// How a [`Slider`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderStyle {
    /// Capped by the available width when drawn.
    pub width: f32,
    pub height: f32,
    pub track_height: f32,
    pub thumb_radius: f32,
    pub track_fill: Color32,
    /// The part of the track before the thumb.
    pub fill: Color32,
    pub thumb_fill: Color32,
    /// The ring around the thumb; its color also tints the hover halo.
    pub thumb_stroke: egui::Stroke,
    pub focus_ring: FocusRing,
}
style_builder! {
    /// The theme's slider: a light knob ringed in the primary color, like shadcn/ui's,
    /// on a track as thin as a progress bar's.
    SliderStyle => SliderStyleBuilder {
    }
    |theme, b| SliderStyle::of(theme)
}

impl SliderStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            width: 160.0,
            height: 32.0,
            track_height: 4.0,
            thumb_radius: 7.0,
            track_fill: theme.colors.gray.l1,
            fill: theme.colors.primary.l6,
            thumb_fill: theme.colors.bg.base,
            thumb_stroke: egui::Stroke::new(1.5, theme.colors.primary.l6),
            focus_ring: theme.focus_ring,
        }
    }
}

/// A slider bound to an `f32` in `range`. It supports dragging, track clicks, arrow
/// keys, Home and End; numeric text entry is left to a text edit. Disable it with
/// `ui.add_enabled`.
///
/// ```ignore
/// ui.add(Slider::new(&mut volume, 0.0..=1.0).aria_label("Volume"));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct Slider<'a> {
    value: &'a mut f32,
    range: RangeInclusive<f32>,
    style: Option<SliderStyle>,
    step: Option<f32>,
    aria_label: Option<String>,
}
impl<'a> Slider<'a> {
    pub fn new(value: &'a mut f32, range: RangeInclusive<f32>) -> Self {
        Self {
            value,
            range,
            style: None,
            step: None,
            aria_label: None,
        }
    }

    /// Defaults to `SliderStyle::builder().build(ui)`.
    pub fn style(mut self, style: SliderStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// The distance between the values the user can pick, counted from the start of the
    /// range: dragging and clicking go to the nearest one, and an arrow key to the next.
    /// The end of the range can always be picked. A value set from code stays as it is
    /// until the user moves the slider.
    ///
    /// Without it any value can be picked, and an arrow key moves by one hundredth of the
    /// range.
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
        self
    }

    /// Name the slider for screen readers when no visible label names it, e.g.
    /// "Volume". Like `aria-label`, it is never drawn.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}
impl Widget for Slider<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| SliderStyle::builder().build(ui));
        draw(ui, self, &style)
    }
}

fn draw(ui: &mut Ui, options: Slider<'_>, style: &SliderStyle) -> Response {
    let Slider {
        value,
        range,
        step,
        aria_label,
        ..
    } = options;
    // A disabled Ui, from `ui.add_enabled(false, ..)` or a parent, fades what it paints.
    let enabled = ui.is_enabled();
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
    let step = step.filter(|s| s.is_finite() && *s > 0.0);
    if enabled {
        if (response.clicked() || response.dragged())
            && let Some(pos) = response.interact_pointer_pos()
        {
            let picked = lo + ((pos.x - x0) / (x1 - x0)).clamp(0.0, 1.0) * (hi - lo);
            *value = step.map_or(picked, |step| nearest(picked, lo, hi, step));
            response.request_focus();
        }
        super::focus::lock_arrows(ui, &response);
        if response.has_focus() {
            let moved = |value: f32, up: bool| match step {
                Some(step) => next(value, lo, step, up),
                None if up => value + (hi - lo) / 100.0,
                None => value - (hi - lo) / 100.0,
            };
            ui.input_mut(|input| {
                // Counted, since a slow frame may bring several presses of a key.
                let mut presses = |key| input.count_and_consume_key(egui::Modifiers::NONE, key);
                for _ in 0..presses(egui::Key::ArrowRight) + presses(egui::Key::ArrowUp) {
                    *value = moved(*value, true);
                }
                for _ in 0..presses(egui::Key::ArrowLeft) + presses(egui::Key::ArrowDown) {
                    *value = moved(*value, false);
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
            aria_label.as_deref().unwrap_or_default(),
        )
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_min_numeric_value(lo as f64);
        node.set_max_numeric_value(hi as f64);
        if let Some(step) = step {
            node.set_numeric_value_step(step as f64);
        }
    });
    // No Context visuals are read: colors come only from the style.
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
        .rect_filled(track, track_radius, style.track_fill);
    ui.painter().rect_filled(
        egui::Rect::from_min_max(track.min, egui::pos2(center.x, track.max.y)),
        track_radius,
        style.fill,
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
        style.thumb_fill,
        egui::Stroke::new(style.thumb_stroke.width, style.thumb_stroke.color),
    );
    super::focus::circle(ui, &response, center, style.thumb_radius, style.focus_ring);
    response.on_hover_cursor(if enabled {
        egui::CursorIcon::PointingHand
    } else {
        egui::CursorIcon::Default
    })
}

/// How far from a step a value may be, in steps, and still count as on it.
const ON_STEP: f64 = 1e-3;

/// The value `steps` steps from `lo`. Counted in `f64`, so 3 steps of 0.05 are 0.15.
fn on_step(lo: f32, step: f32, steps: f64) -> f32 {
    (f64::from(lo) + steps * f64::from(step)) as f32
}

/// The step nearest to `value`, or `hi` if that is nearer, since the last step may fall
/// short of it.
fn nearest(value: f32, lo: f32, hi: f32, step: f32) -> f32 {
    let steps = |value: f32| (f64::from(value) - f64::from(lo)) / f64::from(step);
    let last = (steps(hi) + ON_STEP).floor();
    let at = on_step(lo, step, steps(value).round().min(last));
    if hi - value < (value - at).abs() {
        hi
    } else {
        at
    }
}

/// The step after `value`, or before it.
fn next(value: f32, lo: f32, step: f32, up: bool) -> f32 {
    let steps = (f64::from(value) - f64::from(lo)) / f64::from(step);
    let steps = if up {
        (steps + ON_STEP).floor() + 1.0
    } else {
        (steps - ON_STEP).ceil() - 1.0
    };
    on_step(lo, step, steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_step_counts_from_the_start_and_the_end_can_be_picked() {
        assert_eq!(nearest(19.269, 1.0, 24.0, 1.0), 19.0);
        assert_eq!(nearest(4.4, 0.5, 9.5, 2.0), 4.5);
        assert_eq!(nearest(0.149, 0.0, 1.0, 0.05), 0.15);
        assert_eq!(nearest(-9.6, -10.0, 10.0, 1.0), -10.0);
        // The last step is 9, short of the end.
        assert_eq!(nearest(9.4, 0.0, 10.0, 3.0), 9.0);
        assert_eq!(nearest(9.6, 0.0, 10.0, 3.0), 10.0);
        assert_eq!(nearest(1.0, 0.0, 10.0, 50.0), 0.0);
        assert_eq!(nearest(8.0, 0.0, 10.0, 50.0), 10.0);
    }

    #[test]
    fn an_arrow_key_goes_to_the_step_next_to_a_value_between_two() {
        assert_eq!(next(2.3, 0.0, 1.0, true), 3.0);
        assert_eq!(next(2.3, 0.0, 1.0, false), 2.0);
        assert_eq!(next(2.0, 0.0, 1.0, true), 3.0);
        assert_eq!(next(2.0, 0.0, 1.0, false), 1.0);
        // Every step of 0.05 is reached once, up and down.
        let mut value = 0.0;
        for i in 1..=20 {
            value = next(value, 0.0, 0.05, true);
            assert!((value - i as f32 * 0.05).abs() < 1e-6, "{i}: {value}");
        }
        for i in (0..20).rev() {
            value = next(value, 0.0, 0.05, false);
            assert!((value - i as f32 * 0.05).abs() < 1e-6, "{i}: {value}");
        }
    }

    #[test]
    fn dragging_lands_on_steps_and_code_may_set_any_value() {
        let ctx = egui::Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let mut value = 19.3;
        let mut run = |events: Vec<egui::Event>, step: Option<f32>| {
            let mut result = (0.0, false, egui::Rect::NOTHING);
            ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let mut slider =
                        Slider::new(&mut value, 1.0..=24.0).style(SliderStyle::of(&theme));
                    slider.step = step;
                    let r = ui.add(slider);
                    result = (0.0, r.changed(), r.rect);
                },
            )
            .textures_delta
            .clear();
            result.0 = value;
            result
        };
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        // Drawing does not move a value that code put between two steps.
        let (value, changed, rect) = run(vec![], Some(1.0));
        assert_eq!((value, changed), (19.3, false));
        for (step, whole) in [(Some(1.0), true), (None, false)] {
            let from = rect.left_center() + egui::vec2(20.0, 0.0);
            run(
                vec![egui::Event::PointerMoved(from), button(from, true)],
                step,
            );
            // The first moves are too short to be a drag, and change nothing.
            let (mut picks, mut off_step) = (0, false);
            for x in 0..40 {
                let pos = from + egui::vec2(x as f32 * 1.7, 0.0);
                let (value, changed, _) = run(vec![egui::Event::PointerMoved(pos)], step);
                picks += usize::from(changed);
                off_step |= changed && value.fract() != 0.0;
            }
            assert!(picks > 3, "step {step:?} changed {picks} times");
            assert_eq!(!off_step, whole, "step {step:?}");
            run(vec![button(from, false)], step);
        }
    }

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
                    let style = SliderStyle {
                        width: 200.0,
                        ..SliderStyle::of(&theme)
                    };
                    let slider = Slider::new(&mut value, -10.0..=10.0).style(style).step(1.0);
                    let r = ui.add_enabled(!disabled, slider);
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
        // Two presses in one frame are two steps.
        let twice = vec![key(egui::Key::ArrowLeft, true); 2];
        assert_eq!(run(twice, false, false).0, 7.0);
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
