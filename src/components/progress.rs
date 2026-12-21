//! Theme-driven progress: `Some(0.0..=1.0)` or `None` for indeterminate work.
//! Like egui's `ProgressBar`, it fills the available width unless
//! [`ProgressStyle::width`] is smaller.
use crate::theme::Theme;
use egui::{Color32, Response, Sense, Ui, Widget};

/// How a [`Progress`] bar looks.
#[derive(Clone, Debug, PartialEq)]
pub struct ProgressStyle {
    /// Capped by the available width when drawn; `f32::INFINITY` fills the row.
    pub width: f32,
    pub height: f32,
    pub track_fill: Color32,
    /// The filled part.
    pub fill: Color32,
}
style_builder! {
    /// The theme's bar: as thin as a slider's track, so the two line up.
    ProgressStyle => ProgressStyleBuilder {
    }
    |theme, b| ProgressStyle::of(theme)
}

impl ProgressStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            width: f32::INFINITY,
            height: 4.0,
            track_fill: theme.colors.gray.l1,
            fill: theme.colors.primary.l6,
        }
    }
}

/// A progress bar.
///
/// ```ignore
/// ui.add(Progress::new(Some(0.4)).aria_label("Upload"));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct Progress {
    value: Option<f32>,
    style: Option<ProgressStyle>,
    aria_label: Option<String>,
}
impl Progress {
    /// `Some(0.0..=1.0)` for done work, or `None` for indeterminate work, drawn as a
    /// moving bar.
    pub fn new(value: Option<f32>) -> Self {
        Self {
            value,
            style: None,
            aria_label: None,
        }
    }

    /// Defaults to `ProgressStyle::builder().build(ui)`.
    pub fn style(mut self, style: ProgressStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// The name screen readers read with the value, like `aria-label`, such as
    /// `"Completed"`. It is not drawn.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}
impl Widget for Progress {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| ProgressStyle::builder().build(ui));
        draw(ui, self, &style)
    }
}

fn fraction(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
fn draw(ui: &mut Ui, progress: Progress, style: &ProgressStyle) -> Response {
    let value = progress.value;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(
            style.width.max(0.0).min(ui.available_width().max(0.0)),
            style.height.max(1.0),
        ),
        Sense::hover(),
    );
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::Role::ProgressIndicator);
        info.label = progress.aria_label.clone();
        info.value = value.map(|value| (fraction(value) * 100.0) as f64);
        info
    });
    if ui.is_rect_visible(rect) {
        let radius = rect.height() / 2.0;
        ui.painter().rect_filled(rect, radius, style.track_fill);
        let (start, end) = match value {
            Some(value) => (0.0, fraction(value)),
            None => {
                ui.ctx().request_repaint();
                let phase = ui.input(|i| i.time) as f32 * 0.8;
                let start = (phase.fract() * 1.3 - 0.3).max(0.0);
                (start, (phase.fract() * 1.3).min(1.0))
            }
        };
        if end > start {
            let mut fill = rect;
            fill.min.x = rect.left() + rect.width() * start;
            fill.max.x = rect.left() + rect.width() * end;
            ui.painter().rect_filled(fill, radius, style.fill);
        }
    }
    response
}
#[cfg(test)]
mod tests {
    #[test]
    fn clamps_invalid_progress() {
        for (input, expected) in [
            (f32::NAN, 0.0),
            (f32::INFINITY, 0.0),
            (-1.0, 0.0),
            (2.0, 1.0),
            (0.4, 0.4),
        ] {
            assert_eq!(super::fraction(input), expected);
        }
    }
}
