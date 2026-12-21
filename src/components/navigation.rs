//! Full-width, left-aligned navigation items for sidebars and page outlines.
//!
//! Items are exposed to assistive technology as links. The current item is
//! marked like HTML `aria-current` (see [`Current`]); wrap a list of items in
//! [`Navigation`] to expose it as a navigation landmark.
use super::focus;
use crate::{components::text, theme::Theme};
use egui::{
    Color32, CornerRadius, InnerResponse, Response, Role, Sense, Ui, Vec2, Widget, WidgetInfo,
};

/// How the current item is announced, like HTML `aria-current`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Current {
    /// The current page, e.g. in a sidebar.
    #[default]
    Page,
    /// The current location within a page, e.g. in a table of contents.
    Location,
    /// The current step in a process.
    Step,
}

impl Current {
    fn accesskit(self) -> egui::accesskit::AriaCurrent {
        use egui::accesskit::AriaCurrent;
        match self {
            Self::Page => AriaCurrent::Page,
            Self::Location => AriaCurrent::Location,
            Self::Step => AriaCurrent::Step,
        }
    }
}

/// How a [`NavigationItem`] looks. Start from [`NavigationItemStyle::builder`].
#[derive(Clone, Debug, PartialEq)]
pub struct NavigationItemStyle {
    pub focus_ring: crate::theme::FocusRing,
    /// Height of the item, or more when the label and `inner_margin` need it.
    pub min_height: f32,
    /// Space between the item's edge and its label; top and bottom count only when they
    /// make it taller than `min_height`.
    pub inner_margin: egui::Margin,
    pub corner_radius: CornerRadius,
    pub text: text::TextStyle,
    pub selected_fill: Color32,
    /// The fill of an item that is not the current one, under the pointer.
    pub hover_fill: Color32,
    /// The fill of the current item under the pointer.
    pub selected_hover_fill: Color32,
    pub selected_text_color: Color32,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    NavigationItemStyle => NavigationItemStyleBuilder {
    }
    |theme, b| NavigationItemStyle::of(theme)
}

impl NavigationItemStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            focus_ring: theme.focus_ring,
            min_height: 32.0,
            inner_margin: egui::Margin::symmetric(10, 0),
            corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
            text: text::TextStyle::of(theme, text::TextVariant::Body),
            // Neutral, like shadcn/ui's sidebar: a muted fill marks the current item.
            // The same grays as buttons: an outline button's hover, a surface button's
            // fill and a surface button's hover.
            selected_fill: theme.colors.gray.l1,
            hover_fill: theme.colors.gray.l0,
            selected_hover_fill: theme.colors.gray.l2,
            selected_text_color: theme.colors.fg.base,
        }
    }
}

/// A navigation landmark named `aria_label`, like HTML `<nav aria-label>`, holding
/// [`NavigationItem`]s.
///
/// ```ignore
/// Navigation::new("Docs").show(ui, |ui| {
///     if ui.add(NavigationItem::new("Intro").current(page == "intro")).clicked() {
///         page = "intro";
///     }
/// });
/// ```
#[must_use = "call .show(ui, |ui| ..) to draw the navigation"]
pub struct Navigation {
    aria_label: String,
}

impl Navigation {
    pub fn new(aria_label: impl Into<String>) -> Self {
        Self {
            aria_label: aria_label.into(),
        }
    }

    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        ui.scope_builder(
            egui::UiBuilder::new()
                .accessibility_role(Role::Navigation)
                .accessibility_label(self.aria_label),
            add_contents,
        )
    }
}

/// One full-width item, exposed as a link. Clicks and keyboard activation show in
/// [`Response::clicked`].
#[must_use = "add it with ui.add(..)"]
pub struct NavigationItem {
    label: String,
    current: bool,
    current_kind: Current,
    style: Option<NavigationItemStyle>,
}

impl NavigationItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            current: false,
            current_kind: Current::Page,
            style: None,
        }
    }

    /// Marks the item as the current page or location.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    /// How the current item is announced. Defaults to [`Current::Page`].
    pub fn current_kind(mut self, kind: Current) -> Self {
        self.current_kind = kind;
        self
    }

    pub fn style(mut self, style: NavigationItemStyle) -> Self {
        self.style = Some(style);
        self
    }
}

impl Widget for NavigationItem {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| NavigationItemStyle::builder().build(ui));
        let (label, current) = (self.label.as_str(), self.current);
        let font_id = style.text.font.font_id(ui.ctx());
        let row_height = ui.ctx().fonts_mut(|f| f.row_height(&font_id));
        let height = style
            .min_height
            .max(row_height + style.inner_margin.sum().y);
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Link, ui.is_enabled(), label));
        if current {
            let kind = self.current_kind.accesskit();
            ui.ctx()
                .accesskit_node_builder(response.id, |node| node.set_aria_current(kind));
        }
        let hover = ui.ctx().animate_bool_with_time(
            response.id.with("hover"),
            ui.is_enabled() && (response.hovered() || response.has_focus()),
            0.16,
        );
        let fill = if current {
            style
                .selected_fill
                .lerp_to_gamma(style.selected_hover_fill, hover)
        } else {
            style.hover_fill.gamma_multiply(hover)
        };
        if fill.a() > 0 {
            ui.painter().rect_filled(rect, style.corner_radius, fill);
        }
        let mut text_style = style.text;
        if current {
            text_style.color = style.selected_text_color;
        }
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(rect - style.inner_margin)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            |ui| {
                let style = text::TextStyle {
                    truncate: true,
                    ..text_style
                };
                ui.add(text::Text::new(label).style(style).selectable(false));
            },
        );
        focus::ring(ui, &response, rect, style.corner_radius, style.focus_ring);
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::UiTheme;
    use egui::{Event, RawInput, Shape, pos2};

    /// The fill an item settles on, with or without the pointer over it.
    fn fill(current: bool, hovered: bool) -> Option<Color32> {
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let ctx = egui::Context::default();
        let mut fill = None;
        for frame in 0..30 {
            let mut input = RawInput {
                time: Some(frame as f64 * 0.05),
                ..Default::default()
            };
            if hovered {
                input.events.push(Event::PointerMoved(pos2(20.0, 16.0)));
            }
            let mut output = ctx.run_ui(input, |ui| {
                ui.add(
                    NavigationItem::new("Item")
                        .current(current)
                        .style(NavigationItemStyle::of(&theme)),
                );
            });
            output.textures_delta.clear();
            fill = output.shapes.iter().find_map(|s| match &s.shape {
                Shape::Rect(r) if r.fill.a() > 0 => Some(r.fill),
                _ => None,
            });
        }
        fill
    }

    /// The same grays as buttons: an outline button's hover on a plain item, a surface
    /// button's fill on the current one, and a surface button's hover on that.
    #[test]
    fn items_use_the_button_grays() {
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let gray = theme.colors.gray;
        assert_eq!(fill(false, false), None);
        assert_eq!(fill(false, true), Some(gray.l0));
        assert_eq!(fill(true, false), Some(gray.l1));
        assert_eq!(fill(true, true), Some(gray.l2));
    }
}
