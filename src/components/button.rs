//! A button: text between optional icons, in the theme's colors and sizes.
//!
//! ```no_run
//! # fn show(ui: &mut egui::Ui, saving: bool) {
//! use egui_component::components::{Side, button::{Button, ButtonStyle}};
//! use egui_component::theme::{ButtonSize, ButtonVariant};
//!
//! // A solid, medium button in the foreground color of the theme set with
//! // `egui_component::set_theme`.
//! if ui.add(Button::new("Save")).clicked() {
//!     // save
//! }
//! // Another variant and size of the same theme.
//! let outline = ButtonStyle::builder().variant(ButtonVariant::Outline).size(ButtonSize::Sm).build(ui);
//! ui.add(
//!     Button::new("Save draft")
//!         .style(outline)
//!         .loading(saving)
//!         .spinner_side(Side::End),
//! );
//! // Disabled, like any egui widget.
//! ui.add_enabled(false, Button::new("Submit"));
//! # }
//! ```
use egui::{Align, Color32, ImageSource, Response, StrokeKind, Ui, Widget};

use super::content::{Row, Side, Slot};
use super::focus;
use crate::{
    font::{Font, FontWeight},
    theme::{ButtonMetrics, ButtonPalette, ButtonSize, ButtonVariant, Color, FocusRing, Theme},
};

/// Everything about how a button looks: its colors, sizes, focus ring and text
/// weight. Plain data, so one value can style many buttons, and components drawn as
/// buttons (such as a segmented control's choices) take one.
#[derive(Clone, Debug, PartialEq)]
pub struct ButtonStyle {
    pub palette: ButtonPalette,
    pub metrics: ButtonMetrics,
    pub focus_ring: FocusRing,
    /// The text's font; the theme's size for the button's `size`, `Medium` weight.
    pub font: Font,
}

style_builder! {
    /// A `variant` button of `size` in `color` (the foreground color for `None`), from
    /// the theme set with [`set_theme`](crate::set_theme), light or dark as `ui` is.
    ButtonStyle => ButtonStyleBuilder {
        /// Which variant; `ButtonVariant::Solid` unless set.
        variant: ButtonVariant = ButtonVariant::Solid,
        /// Which size; `ButtonSize::Md` unless set.
        size: ButtonSize = ButtonSize::Md,
        ? /// A color scale from the theme, such as `colors.red`, or `None`; without one it uses the foreground and grays.
        color: Color,
        ~ /// The font to draw with, as [`set_default`](crate::font::set_default) names
        /// one; the default fonts unless set.
        font_family: std::borrow::Cow<'static, str>,
    }
    |theme, b| {
        let mut style = ButtonStyle::of(theme, b.variant, b.color, b.size);
        style.font.family = b.font_family;
        style
    }
}

impl ButtonStyle {
    /// [`ButtonStyle::builder`] for an explicit `theme`.
    pub(crate) fn of(
        theme: &Theme,
        variant: ButtonVariant,
        color: Option<Color>,
        size: ButtonSize,
    ) -> Self {
        Self {
            palette: ButtonPalette::of(theme, variant, color),
            metrics: ButtonMetrics::of(theme, size),
            focus_ring: theme.focus_ring,
            font: Font::new(theme.button.get(size).text_size, FontWeight::Medium),
        }
    }
}

/// A button, added with `ui.add(Button::new(text))`; returns the usual
/// [`egui::Response`].
///
/// Every setting is optional. Without any, it is a solid, medium button in the
/// foreground color of the theme set with [`set_theme`](crate::set_theme).
/// Disable it with `ui.add_enabled(false, ..)`.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Button<'a> {
    text: String,
    style: Option<ButtonStyle>,
    icon_left: Option<ImageSource<'a>>,
    icon_right: Option<ImageSource<'a>>,
    width: Option<f32>,
    content_align: Align,
    loading: bool,
    spinner_side: Side,
    aria_label: Option<String>,
    tab_stop: bool,
    role: egui::Role,
}

impl<'a> Button<'a> {
    /// A button showing `text`; an empty text makes an icon-only button.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: None,
            icon_left: None,
            icon_right: None,
            width: None,
            content_align: Align::Center,
            loading: false,
            spinner_side: Side::Start,
            aria_label: None,
            tab_stop: true,
            role: egui::Role::Button,
        }
    }

    /// How it looks, such as
    /// `ButtonStyle::builder().variant(ButtonVariant::Outline).size(ButtonSize::Sm).build(ui)`; a
    /// solid, medium button in the foreground color by default.
    #[inline]
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// An icon before the text, drawn in the text's color.
    #[inline]
    pub fn icon_left(mut self, icon: impl Into<ImageSource<'a>>) -> Self {
        self.icon_left = Some(icon.into());
        self
    }

    /// An icon after the text, drawn in the text's color.
    #[inline]
    pub fn icon_right(mut self, icon: impl Into<ImageSource<'a>>) -> Self {
        self.icon_right = Some(icon.into());
        self
    }

    /// A fixed width; text that does not fit ends in "…". Without it, the button is as
    /// wide as its content.
    #[inline]
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Where the content sits inside a wider button; centered by default.
    #[inline]
    pub fn content_align(mut self, align: Align) -> Self {
        self.content_align = align;
        self
    }

    /// Shows a spinner in place of the icon at [`spinner_side`](Self::spinner_side).
    /// A loading button keeps keyboard focus but ignores clicks.
    #[inline]
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Where a loading button's spinner goes, in place of the icon at that side;
    /// `Side::Start` (before the text) by default.
    #[inline]
    pub fn spinner_side(mut self, side: Side) -> Self {
        self.spinner_side = side;
        self
    }

    /// Names the button for screen readers when its text alone is unclear or empty,
    /// e.g. "Delete Buy milk" for one of many Delete buttons. Like `aria-label`, it
    /// replaces the text and is never drawn.
    #[inline]
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// `false` keeps the button clickable but out of the Tab order, for composite
    /// widgets that manage focus with arrow keys (roving tabindex).
    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// What screen readers announce, such as a link for a link drawn as a button.
    pub(crate) fn role(mut self, role: egui::Role) -> Self {
        self.role = role;
        self
    }
}

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| ButtonStyle::builder().build(ui));
        draw(ui, &self, &style)
    }
}

/// Draws a button. A disabled `ui` (such as inside `ui.add_enabled(false, ..)`) makes
/// it disabled, and egui fades it.
fn draw(ui: &mut Ui, button: &Button<'_>, style: &ButtonStyle) -> Response {
    let metrics = &style.metrics;
    let palette = &style.palette;
    let text = button.text.as_str();
    let behavior = button;
    let look = button;
    let enabled = ui.is_enabled();

    let has_text = !text.is_empty();
    // The spinner takes the place of the icon at its side.
    let row = Row {
        start: Slot::pick(
            behavior.loading,
            behavior.spinner_side,
            Side::Start,
            look.icon_left.as_ref(),
        ),
        end: Slot::pick(
            behavior.loading,
            behavior.spinner_side,
            Side::End,
            look.icon_right.as_ref(),
        ),
        icon_size: metrics.icon_size,
        gap: metrics.icon_spacing,
    };
    let icon_width = row.extra_width(has_text);

    // 固定宽度模式下限制文字可用宽度，否则不限制（自动撑开）
    let max_text_width = look
        .width
        .map(|w| (w - metrics.inner_margin.sum().x - icon_width).max(0.0))
        .unwrap_or(f32::INFINITY);

    let text_color = palette.text_color;

    let galley = {
        let font_id = style.font.font_id(ui.ctx());

        let full_galley =
            ui.painter()
                .layout_no_wrap(text.to_string(), font_id.clone(), text_color);

        if max_text_width == f32::INFINITY || full_galley.size().x <= max_text_width {
            full_galley
        } else {
            let ellipsis = "…";
            let ellipsis_galley =
                ui.painter()
                    .layout_no_wrap(ellipsis.to_string(), font_id.clone(), text_color);
            let available = (max_text_width - ellipsis_galley.size().x).max(0.0);

            let chars: Vec<char> = text.chars().collect();
            let mut lo = 0usize;
            let mut hi = chars.len();
            while lo < hi {
                let mid = (lo + hi).div_ceil(2);
                let candidate: String = chars[..mid].iter().collect();
                let g = ui
                    .painter()
                    .layout_no_wrap(candidate, font_id.clone(), text_color);
                if g.size().x <= available {
                    lo = mid;
                } else {
                    hi = mid - 1;
                }
            }

            let truncated: String = chars[..lo].iter().collect::<String>() + ellipsis;
            ui.painter().layout_no_wrap(truncated, font_id, text_color)
        }
    };

    // 用截断后的实际宽度计算内容总宽度
    let content_width = row.width(has_text.then(|| galley.size().x));

    let total_width = look
        .width
        .unwrap_or(content_width + metrics.inner_margin.sum().x);
    let content_height = galley.size().y.max(metrics.icon_size);
    let height = metrics
        .min_height
        .max(content_height + metrics.inner_margin.sum().y);
    let size = egui::vec2(total_width, height);

    let sense = if !enabled {
        egui::Sense::hover()
    } else if behavior.loading {
        // Loading stays focusable without clicking (like `aria-disabled`), so a
        // keyboard user who just activated it does not lose focus.
        egui::Sense::FOCUSABLE
    } else if behavior.tab_stop {
        egui::Sense::click()
    } else {
        egui::Sense::CLICK
    };
    // Like egui's Button: the button fills the space the layout gives it, so a
    // justified layout stretches it, and the painted and clickable areas match.
    let response = ui.allocate_response(size, sense);
    let rect = response.rect;
    let interactive = enabled && !behavior.loading;
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            behavior.role,
            interactive,
            behavior.aria_label.as_deref().unwrap_or(text),
        )
    });
    // Buttons inside a menu popup take part in its arrow-key navigation.
    super::menu_nav::register(&response, false);

    // 绘制背景 (0.2s 渐变)
    let is_hovered = response.hovered() && interactive;
    let animation_factor = ui
        .ctx()
        .animate_bool_with_time(response.id, is_hovered, 0.2);

    let fill_color = if !interactive {
        palette.fill
    } else if response.is_pointer_button_down_on() {
        palette.active_fill
    } else {
        let base_rgba = egui::Rgba::from(palette.fill);
        let hover_rgba = egui::Rgba::from(palette.hover_fill);
        let mixed_rgba = base_rgba * (1.0 - animation_factor) + hover_rgba * animation_factor;
        Color32::from(mixed_rgba)
    };

    ui.painter().rect(
        rect,
        metrics.corner_radius,
        fill_color,
        palette.stroke,
        StrokeKind::Inside,
    );

    let cursor_x = match look.content_align {
        Align::Min => rect.left() + f32::from(metrics.inner_margin.left),
        Align::Center => rect.center().x - content_width / 2.0,
        Align::Max => rect.right() - f32::from(metrics.inner_margin.right) - content_width,
    };

    row.paint(
        ui,
        cursor_x,
        rect.center().y,
        has_text.then_some(&galley),
        text_color,
    );

    focus::ring(ui, &response, rect, metrics.corner_radius, style.focus_ring);

    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response.on_hover_cursor(egui::CursorIcon::NotAllowed)
    }
}
