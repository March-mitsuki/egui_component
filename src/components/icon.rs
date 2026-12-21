use super::focus;
use egui::{ImageSource, Response, Sense, Ui, Widget};

use crate::theme::{FocusRing, Theme};

/// How an [`Icon`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct IconStyle {
    /// The square the icon takes in the layout; the icon is centered in it.
    pub box_size: f32,
    pub icon_size: f32,
    /// Tint for the icon.
    pub color: egui::Color32,
    pub focus_ring: FocusRing,
}
style_builder! {
    /// The theme's icon: body text size, base text color.
    IconStyle => IconStyleBuilder {
    }
    |theme, b| IconStyle::of(theme)
}

impl IconStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            box_size: theme.text_size.md,
            icon_size: theme.text_size.md,
            color: theme.colors.fg.base,
            focus_ring: theme.focus_ring,
        }
    }
}

/// A tinted icon. Decorative and out of the Tab order unless given a sense and an
/// [`Icon::aria_label`].
///
/// ```ignore
/// ui.add(Icon::new(ICONS.check.clone()));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct Icon<'a> {
    source: ImageSource<'a>,
    style: Option<IconStyle>,
    aria_label: Option<String>,
    sense: Sense,
}
impl<'a> Icon<'a> {
    pub fn new(source: impl Into<ImageSource<'a>>) -> Self {
        Self {
            source: source.into(),
            style: None,
            aria_label: None,
            sense: Sense::hover(),
        }
    }

    /// Defaults to `IconStyle::builder().build(ui)`.
    pub fn style(mut self, style: IconStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Screen-reader name, like `aria-label`; never drawn. With it an interactive icon
    /// is exposed as a button and a hover-only icon as a named image. Without it a
    /// hover-only icon is decorative and hidden from screen readers.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// `Sense::hover()` (default) keeps the icon decorative and out of the Tab order.
    /// Pass `Sense::click()` or `Sense::drag()` to make it interactive, for example a
    /// drag handle, and give it an [`Icon::aria_label`]. For a plain icon button use
    /// [`IconButton`](super::icon_button::IconButton).
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }
}
impl Widget for Icon<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| IconStyle::builder().build(ui));
        draw(ui, self, &style)
    }
}

/// Debug builds warn once per icon that is interactive but has no `aria_label`.
fn draw(ui: &mut Ui, icon: Icon<'_>, style: &IconStyle) -> Response {
    let box_size = egui::vec2(style.box_size, style.box_size);
    let (rect, response) = ui.allocate_at_least(box_size, icon.sense);
    let interactive = icon.sense.interactive();
    match &icon.aria_label {
        Some(label) => {
            let role = if interactive {
                egui::Role::Button
            } else {
                egui::Role::Image
            };
            response.widget_info(|| egui::WidgetInfo::labeled(role, ui.is_enabled(), label));
        }
        None if interactive && cfg!(debug_assertions) => {
            let key = response.id.with("icon-missing-aria-label");
            let warned = ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or(key, false), true));
            if !warned {
                tracing::warn!(
                    "interactive icon {:?} has no aria_label; screen readers cannot name it",
                    response.id
                );
            }
        }
        None => {}
    }

    let icon_size = egui::vec2(style.icon_size, style.icon_size);
    let icon_rect = egui::Align2::CENTER_CENTER.align_size_within_rect(icon_size, rect);

    egui::Image::new(icon.source)
        .tint(style.color)
        .paint_at(ui, icon_rect);

    focus::ring(
        ui,
        &response,
        rect,
        egui::CornerRadius::same(2),
        style.focus_ring,
    );
    response
}
