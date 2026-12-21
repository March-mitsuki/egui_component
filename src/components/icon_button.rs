//! A square button that shows an icon alone.
//!
//! ```no_run
//! # fn show(ui: &mut egui::Ui) {
//! use egui_component::components::icon_button::{IconButton, IconButtonStyle};
//! use egui_component::icon::lucide;
//! use egui_component::theme::{ButtonSize, ButtonVariant};
//!
//! // The icon is all it shows, so screen readers announce the label.
//! if ui.add(IconButton::new(lucide::TRASH, "Delete")).clicked() {
//!     // delete
//! }
//! let ghost = IconButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui);
//! ui.add(IconButton::new(lucide::X, "Close").style(ghost));
//! # }
//! ```
use egui::{
    Color32, CornerRadius, Image, ImageSource, Rect, Response, Rgba, Sense, StrokeKind, Ui, Widget,
    vec2,
};

use crate::theme::{ButtonPalette, ButtonSize, ButtonVariant, Color, FocusRing, Theme};

use super::focus;

/// How an icon button looks.
#[derive(Clone, Debug, PartialEq)]
pub struct IconButtonStyle {
    pub palette: ButtonPalette,
    pub width: f32,
    pub height: f32,
    pub icon_size: f32,
    pub corner_radius: CornerRadius,
    pub focus_ring: FocusRing,
}

style_builder! {
    /// A `variant` icon button of `size` in `color` (the foreground color for `None`),
    /// from the theme set with [`set_theme`](crate::set_theme), light or dark as `ui` is.
    IconButtonStyle => IconButtonStyleBuilder {
        /// Which variant; `ButtonVariant::Solid` unless set.
        variant: ButtonVariant = ButtonVariant::Solid,
        /// Which size; `ButtonSize::Md` unless set.
        size: ButtonSize = ButtonSize::Md,
        ? /// A color scale from the theme, such as `colors.red`, or `None`; without one it uses the foreground and grays.
        color: Color,
    }
    |theme, b| IconButtonStyle::of(theme, b.variant, b.color, b.size)
}

impl IconButtonStyle {
    /// [`IconButtonStyle::builder`] for an explicit `theme`.
    pub(crate) fn of(
        theme: &Theme,
        variant: ButtonVariant,
        color: Option<Color>,
        size: ButtonSize,
    ) -> Self {
        let (button, radius) = match size {
            ButtonSize::Xs => (theme.button.xs, theme.corner_radius.md),
            ButtonSize::Sm => (theme.button.sm, theme.corner_radius.md),
            ButtonSize::Md => (theme.button.md, theme.corner_radius.lg),
            ButtonSize::Lg => (theme.button.lg, theme.corner_radius.lg),
        };
        Self {
            palette: ButtonPalette::of(theme, variant, color),
            width: button.min_height,
            height: button.min_height,
            icon_size: button.icon_size,
            corner_radius: CornerRadius::same(radius as u8),
            focus_ring: theme.focus_ring,
        }
    }
}

/// A button that shows `icon` alone, added with `ui.add(IconButton::new(icon, label))`.
/// `aria_label` is the name screen readers announce, like `aria-label`, since it has
/// no other text; it is not drawn. Disable it with `ui.add_enabled(false, ..)`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct IconButton<'a> {
    icon: ImageSource<'a>,
    aria_label: String,
    style: Option<IconButtonStyle>,
}

impl<'a> IconButton<'a> {
    pub fn new(icon: impl Into<ImageSource<'a>>, aria_label: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            aria_label: aria_label.into(),
            style: None,
        }
    }

    /// How it looks; a solid, medium icon button in the foreground color by default.
    #[inline]
    pub fn style(mut self, style: IconButtonStyle) -> Self {
        self.style = Some(style);
        self
    }
}

impl Widget for IconButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| IconButtonStyle::builder().build(ui));
        let Self {
            icon, aria_label, ..
        } = self;
        let aria_label = aria_label.as_str();
        let size = vec2(style.width, style.height);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), aria_label)
        });
        super::menu_nav::register(&response, false);

        // 绘制背景 (0.2s 渐变)
        let is_hovered = response.hovered();
        let animation_factor = ui
            .ctx()
            .animate_bool_with_time(response.id, is_hovered, 0.2);

        let fill_color = if response.is_pointer_button_down_on() {
            style.palette.active_fill
        } else {
            let base_rgba = Rgba::from(style.palette.fill);
            let hover_rgba = Rgba::from(style.palette.hover_fill);
            let mixed_rgba = base_rgba * (1.0 - animation_factor) + hover_rgba * animation_factor;
            Color32::from(mixed_rgba)
        };

        ui.painter().rect(
            rect,
            style.corner_radius,
            fill_color,
            style.palette.stroke,
            StrokeKind::Inside,
        );

        // 居中绘制图标
        let icon_size = vec2(style.icon_size, style.icon_size);
        let icon_rect = Rect::from_center_size(rect.center(), icon_size);
        Image::new(icon)
            .tint(style.palette.text_color)
            .paint_at(ui, icon_rect);

        focus::ring(ui, &response, rect, style.corner_radius, style.focus_ring);
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}
