use super::focus;
use egui::{Color32, CornerRadius, Stroke, StrokeKind, Ui};

use crate::{
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    font::weight::FontWeight,
    theme::{ButtonPalette, ButtonSize, ButtonVariant, Color, Theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum ButtonState {
    #[default]
    None,
    Disable,
    Loading,
}

#[derive(Clone)]
pub struct Style {
    pub focus_ring: crate::theme::FocusRing,
    pub padding_x: f32,
    pub height: f32,
    pub corner_radius: CornerRadius,
    pub text_size: f32,
    /// The text's weight; `Medium` by default.
    pub font_weight: FontWeight,
    pub icon_size: f32,
    pub palette: ButtonPalette,
    pub icon_left: ButtonIcon,
    pub icon_right: ButtonIcon,
    /// 图标和文字之间的间距
    pub gap: f32,
    /// 是否强制固定宽度
    pub width: Option<f32>,
    /// 整组内容的水平对齐方式，默认居中。
    pub content_align: egui::Align,
}

#[derive(Clone)]
pub enum ButtonIcon {
    None,
    Some(egui::ImageSource<'static>),
}

impl Style {
    /// color 为 None 时，使用 theme.fg （黑/白）作为按钮颜色
    pub fn new(
        theme: &Theme,
        color: Option<Color>,
        size: ButtonSize,
        variant: ButtonVariant,
        icon_left: ButtonIcon,
        icon_right: ButtonIcon,
    ) -> Self {
        let (height, padding_x, text_size, icon_size, corner_radius, gap) = match size {
            ButtonSize::Xs => (
                theme.button.xs.size,
                theme.button.xs.padding,
                theme.button.xs.text_size,
                theme.button.xs.icon_size,
                CornerRadius::same(theme.corner_radius.md as u8),
                theme.button.xs.gap,
            ),
            ButtonSize::Sm => (
                theme.button.sm.size,
                theme.button.sm.padding,
                theme.button.sm.text_size,
                theme.button.sm.icon_size,
                CornerRadius::same(theme.corner_radius.md as u8),
                theme.button.sm.gap,
            ),
            ButtonSize::Md => (
                theme.button.md.size,
                theme.button.md.padding,
                theme.button.md.text_size,
                theme.button.md.icon_size,
                CornerRadius::same(theme.corner_radius.lg as u8),
                theme.button.md.gap,
            ),
            ButtonSize::Lg => (
                theme.button.lg.size,
                theme.button.lg.padding,
                theme.button.lg.text_size,
                theme.button.lg.icon_size,
                CornerRadius::same(theme.corner_radius.lg as u8),
                theme.button.lg.gap,
            ),
        };
        let palette = match_button_palette(theme, color, variant);
        Self {
            focus_ring: theme.focus_ring,
            height,
            padding_x,
            text_size,
            font_weight: FontWeight::Medium,
            icon_size,
            corner_radius,
            palette,
            icon_left,
            icon_right,
            gap,
            width: None,
            content_align: egui::Align::Center,
        }
    }

    pub fn new_solid_xs(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Xs,
            ButtonVariant::Solid,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_solid_xs_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Xs,
            ButtonVariant::Solid,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_solid_sm(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Sm,
            ButtonVariant::Solid,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_solid_sm_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Sm,
            ButtonVariant::Solid,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_solid_md(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Md,
            ButtonVariant::Solid,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_solid_md_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Md,
            ButtonVariant::Solid,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_solid_lg(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Lg,
            ButtonVariant::Solid,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_solid_lg_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Lg,
            ButtonVariant::Solid,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_surface_xs(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Xs,
            ButtonVariant::Surface,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_surface_xs_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Xs,
            ButtonVariant::Surface,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_surface_sm(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Sm,
            ButtonVariant::Surface,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_surface_sm_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Sm,
            ButtonVariant::Surface,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_surface_md(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Md,
            ButtonVariant::Surface,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_surface_md_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Md,
            ButtonVariant::Surface,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_surface_lg(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Lg,
            ButtonVariant::Surface,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_surface_lg_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Lg,
            ButtonVariant::Surface,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_outline_xs(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Xs,
            ButtonVariant::Outline,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_outline_xs_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Xs,
            ButtonVariant::Outline,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_outline_sm(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Sm,
            ButtonVariant::Outline,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_outline_sm_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Sm,
            ButtonVariant::Outline,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_outline_md(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Md,
            ButtonVariant::Outline,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_outline_md_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Md,
            ButtonVariant::Outline,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_outline_lg(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Lg,
            ButtonVariant::Outline,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_outline_lg_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Lg,
            ButtonVariant::Outline,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_ghost_xs(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Xs,
            ButtonVariant::Ghost,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_ghost_xs_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Xs,
            ButtonVariant::Ghost,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_ghost_sm(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Sm,
            ButtonVariant::Ghost,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_ghost_sm_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Sm,
            ButtonVariant::Ghost,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_ghost_md(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Md,
            ButtonVariant::Ghost,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_ghost_md_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Md,
            ButtonVariant::Ghost,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_ghost_lg(theme: &Theme) -> Self {
        Self::new(
            theme,
            None,
            ButtonSize::Lg,
            ButtonVariant::Ghost,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn new_ghost_lg_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            ButtonSize::Lg,
            ButtonVariant::Ghost,
            ButtonIcon::None,
            ButtonIcon::None,
        )
    }

    pub fn padding_x(mut self, padding_x: f32) -> Self {
        self.padding_x = padding_x;
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.corner_radius = corner_radius;
        self
    }

    pub fn text_size(mut self, text_size: f32) -> Self {
        self.text_size = text_size;
        self
    }

    pub fn font_weight(mut self, font_weight: FontWeight) -> Self {
        self.font_weight = font_weight;
        self
    }

    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    pub fn palette(mut self, palette: ButtonPalette) -> Self {
        self.palette = palette;
        self
    }

    pub fn icon_left(mut self, icon_left: ButtonIcon) -> Self {
        self.icon_left = icon_left;
        self
    }

    pub fn icon_right(mut self, icon_right: ButtonIcon) -> Self {
        self.icon_right = icon_right;
        self
    }

    pub fn gap(mut self, spacing: f32) -> Self {
        self.gap = spacing;
        self
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    pub fn content_align(mut self, align: egui::Align) -> Self {
        self.content_align = align;
        self
    }
}

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    /// Disabled or loading; `ButtonState::None` (default) is clickable.
    pub state: ButtonState,
    /// Screen-reader name, like `aria-label`; never drawn. `None` (default) uses the button text.
    pub aria_label: Option<&'a str>,
}
impl<'a> Options<'a> {
    pub fn state(mut self, state: ButtonState) -> Self {
        self.state = state;
        self
    }

    /// Name the button for screen readers when its text alone is unclear or empty, e.g.
    /// "Delete Buy milk" for one of many Delete buttons. Like `aria-label`, it replaces
    /// the text.
    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }
}

pub fn render(ui: &mut Ui, text: &str, style: Style, options: Options<'_>) -> egui::Response {
    render_inner(ui, text, style, options, true)
}

/// `tab_stop: false` keeps the button clickable but out of the Tab order, for
/// composite widgets that manage focus with arrow keys (roving tabindex).
pub(super) fn render_inner(
    ui: &mut Ui,
    text: &str,
    style: Style,
    options: Options<'_>,
    tab_stop: bool,
) -> egui::Response {
    draw(ui, text, style, options, tab_stop, egui::Role::Button)
}

/// Draws a button that screen readers announce as `role`, such as a link that looks
/// like a button.
pub(super) fn draw(
    ui: &mut Ui,
    text: &str,
    style: Style,
    options: Options<'_>,
    tab_stop: bool,
    role: egui::Role,
) -> egui::Response {
    let mut font_id = egui::TextStyle::Button.resolve(ui.style());
    font_id.size = style.text_size;

    let icon_size = style.icon_size;
    let has_text = !text.is_empty();
    let is_loading = options.state == ButtonState::Loading;

    let has_left_icon = matches!(style.icon_left, ButtonIcon::Some(_));
    let has_right_icon = matches!(style.icon_right, ButtonIcon::Some(_));
    let gap_after_spinner = has_left_icon || has_text;
    let gap_before_text = has_left_icon && has_text;
    let gap_before_right = has_right_icon && (is_loading || has_left_icon || has_text);

    let icon_count = u8::from(is_loading) + u8::from(has_left_icon) + u8::from(has_right_icon);
    let gap_count = u8::from(is_loading && gap_after_spinner)
        + u8::from(gap_before_text)
        + u8::from(gap_before_right);
    let icon_width = f32::from(icon_count) * icon_size + f32::from(gap_count) * style.gap;

    // 固定宽度模式下限制文字可用宽度，否则不限制（自动撑开）
    let max_text_width = style
        .width
        .map(|w| (w - style.padding_x * 2.0 - icon_width).max(0.0))
        .unwrap_or(f32::INFINITY);

    let text_color = match options.state {
        ButtonState::Disable => style.palette.text_color.gamma_multiply(0.4),
        _ => style.palette.text_color,
    };

    let galley = {
        let font_family = FONT_MANAGER.get_egui_font_family(
            ui.ctx(),
            DEFAULT_FONT_FAMILY_ALIAS,
            style.font_weight,
            false,
        );
        let font_id = egui::FontId::new(style.text_size, font_family);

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
    let content_width = icon_width + if has_text { galley.size().x } else { 0.0 };

    let total_width = style.width.unwrap_or(content_width + style.padding_x * 2.0);
    let size = egui::vec2(total_width, style.height);

    let sense = match options.state {
        ButtonState::None if tab_stop => egui::Sense::click(),
        ButtonState::None => egui::Sense::CLICK,
        // Loading stays focusable without clicking (like `aria-disabled`), so a
        // keyboard user who just activated it does not lose focus.
        ButtonState::Loading => egui::Sense::FOCUSABLE,
        ButtonState::Disable => egui::Sense::hover(),
    };
    // Like egui's Button: the button fills the space the layout gives it, so a
    // justified layout stretches it, and the painted and clickable areas match.
    let response = ui.allocate_response(size, sense);
    let rect = response.rect;
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            role,
            options.state == ButtonState::None && ui.is_enabled(),
            options.aria_label.unwrap_or(text),
        )
    });
    // Buttons inside a menu popup take part in its arrow-key navigation.
    super::menu_nav::register(&response, false);

    // 绘制背景 (0.2s 渐变)
    let is_hovered = response.hovered() && options.state == ButtonState::None;
    let animation_factor = ui
        .ctx()
        .animate_bool_with_time(response.id, is_hovered, 0.2);

    let fill_color = match options.state {
        ButtonState::Disable => style.palette.normal_bg.gamma_multiply(0.5),
        ButtonState::Loading => style.palette.normal_bg,
        ButtonState::None => {
            if response.is_pointer_button_down_on() {
                style.palette.active_bg
            } else {
                let base_rgba = egui::Rgba::from(style.palette.normal_bg);
                let hover_rgba = egui::Rgba::from(style.palette.hover_bg);
                let mixed_rgba =
                    base_rgba * (1.0 - animation_factor) + hover_rgba * animation_factor;
                Color32::from(mixed_rgba)
            }
        }
    };

    let stroke = match options.state {
        ButtonState::Disable => Stroke::new(
            style.palette.stroke.width,
            style.palette.stroke.color.gamma_multiply(0.4),
        ),
        _ => style.palette.stroke,
    };

    ui.painter().rect(
        rect,
        style.corner_radius,
        fill_color,
        stroke,
        StrokeKind::Inside,
    );

    let mut cursor_x = match style.content_align {
        egui::Align::Min => rect.left() + style.padding_x,
        egui::Align::Center => rect.center().x - content_width / 2.0,
        egui::Align::Max => rect.right() - style.padding_x - content_width,
    };

    // Loading spinner（始终在最左边，icon_left 紧随其后）
    if is_loading {
        let spinner_center = egui::pos2(cursor_x + icon_size / 2.0, rect.center().y);
        let radius = icon_size / 2.0 - 1.5;
        let time = ui.input(|i| i.time);
        let start_angle = time * std::f64::consts::TAU;
        let end_angle = start_angle + 240f64.to_radians();
        let n_points = 20usize;
        let points: Vec<egui::Pos2> = (0..=n_points)
            .map(|i| {
                let angle = start_angle + (end_angle - start_angle) * (i as f64 / n_points as f64);
                let (sin, cos) = angle.sin_cos();
                spinner_center + egui::vec2(cos as f32, sin as f32) * radius
            })
            .collect();
        ui.painter()
            .add(egui::Shape::line(points, Stroke::new(1.5_f32, text_color)));
        ui.ctx().request_repaint();
        cursor_x += icon_size;
        if gap_after_spinner {
            cursor_x += style.gap;
        }
    }

    // 左侧图标
    if let ButtonIcon::Some(icon) = style.icon_left.clone() {
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(cursor_x + icon_size / 2.0, rect.center().y),
            egui::vec2(icon_size, icon_size),
        );
        egui::Image::new(icon)
            .tint(text_color)
            .paint_at(ui, icon_rect);
        cursor_x += icon_size;
        if gap_before_text {
            cursor_x += style.gap;
        }
    }

    // 文字
    if has_text {
        let text_pos = egui::pos2(cursor_x, rect.center().y - galley.size().y / 2.0);
        ui.painter().galley(text_pos, galley.clone(), text_color);
        cursor_x += galley.size().x;
    }

    // 右侧图标
    if let ButtonIcon::Some(icon) = style.icon_right {
        if gap_before_right {
            cursor_x += style.gap;
        }
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(cursor_x + icon_size / 2.0, rect.center().y),
            egui::vec2(icon_size, icon_size),
        );
        egui::Image::new(icon)
            .tint(text_color)
            .paint_at(ui, icon_rect);
    }

    focus::ring(ui, &response, rect, style.corner_radius, style.focus_ring);

    match options.state {
        ButtonState::Disable => response.on_hover_cursor(egui::CursorIcon::NotAllowed),
        _ => response.on_hover_cursor(egui::CursorIcon::PointingHand),
    }
}

pub fn match_button_palette(
    theme: &Theme,
    color: Option<Color>,
    variant: ButtonVariant,
) -> ButtonPalette {
    match color {
        Some(color) => color.to_button_palette(variant),
        None => match variant {
            ButtonVariant::Solid => ButtonPalette {
                normal_bg: theme.colors.fg.base,
                hover_bg: theme.colors.fg.base.gamma_multiply(0.8),
                active_bg: theme.colors.fg.base.gamma_multiply(0.7),
                text_color: theme.colors.bg.base,
                stroke: Stroke::NONE,
            },
            // A muted gray fill with foreground text, like shadcn/ui's secondary button.
            ButtonVariant::Surface => ButtonPalette {
                normal_bg: theme.colors.gray.l0,
                hover_bg: theme.colors.gray.l1,
                active_bg: theme.colors.gray.l2,
                text_color: theme.colors.fg.base,
                stroke: Stroke::NONE,
            },
            // The page's background inside a quiet border, muted on hover.
            ButtonVariant::Outline => ButtonPalette {
                normal_bg: theme.colors.bg.base,
                hover_bg: theme.colors.gray.l0,
                active_bg: theme.colors.gray.l1,
                text_color: theme.colors.fg.base,
                stroke: Stroke::new(1.0_f32, theme.colors.gray.l2),
            },
            ButtonVariant::Ghost => ButtonPalette {
                normal_bg: Color32::TRANSPARENT,
                hover_bg: theme.colors.gray.l0,
                active_bg: theme.colors.gray.l1,
                text_color: theme.colors.fg.base,
                stroke: Stroke::NONE,
            },
        },
    }
}
