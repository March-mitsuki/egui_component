use super::focus;
use egui::{Color32, CornerRadius, Popup, Response, Sense, Stroke, Ui};

use crate::theme::{Color, InputPalette, Theme};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectSize {
    Xs,
    Sm,
    Md,
    Lg,
}

#[derive(Clone)]
pub struct Style {
    pub focus_ring: crate::theme::FocusRing,
    pub height: f32,
    pub padding_x: f32,
    pub corner_radius: CornerRadius,
    pub text_size: f32,
    pub icon_size: f32,
    pub gap: f32,
    pub width: Option<f32>,

    /// Trigger colors; "focus" is the open popup. `focus_stroke`'s color also
    /// marks the selected item.
    pub palette: InputPalette,

    // Icon Settings
    pub arrow_icon_size: f32,
    pub arrow_icon_color: Color32,

    // Popup Settings
    pub popup_align: egui::RectAlign,
    pub popup_gap: f32,
    pub popup_frame: egui::Frame,
    pub popup_max_height: f32,
}

impl Style {
    pub fn new(theme: &Theme, color: Option<Color>, size: SelectSize) -> Self {
        // The same sizes as a button of the same size, as shadcn/ui's select trigger.
        let (button, radius) = match size {
            SelectSize::Xs => (theme.button.xs, theme.corner_radius.md),
            SelectSize::Sm => (theme.button.sm, theme.corner_radius.md),
            SelectSize::Md => (theme.button.md, theme.corner_radius.lg),
            SelectSize::Lg => (theme.button.lg, theme.corner_radius.lg),
        };

        let focus_color = match color {
            Some(c) => c.normal(),
            None => theme.colors.primary.normal(),
        };

        Self {
            focus_ring: theme.focus_ring,
            height: button.size,
            padding_x: button.padding,
            corner_radius: CornerRadius::same(radius as u8),
            text_size: button.text_size,
            icon_size: button.icon_size,
            gap: button.gap,
            width: None,

            // Like an outline text_edit: the page's background in a quiet border.
            palette: InputPalette {
                normal_bg: Color32::TRANSPARENT,
                hover_bg: theme.colors.gray.l0,
                focus_bg: Color32::TRANSPARENT,
                text_color: theme.colors.fg.base,
                placeholder_color: super::utils::muted_text(theme),
                border_stroke: Stroke::new(1.0_f32, super::utils::control_border(theme)),
                hover_stroke: Stroke::new(1.0_f32, super::utils::control_border(theme)),
                focus_stroke: Stroke::new(1.5_f32, focus_color),
                invalid_stroke: Stroke::new(1.0_f32, theme.colors.red.normal()),
            },

            // Icon
            arrow_icon_size: button.icon_size,
            arrow_icon_color: super::utils::muted_text(theme),

            // Popup
            popup_align: egui::RectAlign::BOTTOM_START,
            popup_gap: 4.0,
            popup_frame: super::utils::popover_frame(theme),
            popup_max_height: 200.0,
        }
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }

    pub fn popup_max_height(mut self, max_height: f32) -> Self {
        self.popup_max_height = max_height;
        self
    }
}

/// Behavior and content of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// Shown while nothing is selected. Defaults to "Select...".
    pub placeholder: &'a str,
    pub disabled: bool,
    /// Draws the invalid border, e.g. after failed validation.
    pub is_invalid: bool,
    /// When the popup closes. Defaults to `CloseOnClick`.
    pub popup_close_behavior: egui::PopupCloseBehavior,
    /// Screen-reader name, like `aria-label`; never drawn. `None` (default) leaves the
    /// name to a [`field`](super::field) label, if any.
    pub aria_label: Option<&'a str>,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            placeholder: "Select...",
            disabled: false,
            is_invalid: false,
            popup_close_behavior: egui::PopupCloseBehavior::CloseOnClick,
            aria_label: None,
        }
    }
}
impl<'a> Options<'a> {
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn popup_close_behavior(mut self, behavior: egui::PopupCloseBehavior) -> Self {
        self.popup_close_behavior = behavior;
        self
    }

    /// Name the select for screen readers when no visible label names it, e.g.
    /// "Project". The selected text stays its value.
    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }
}

pub fn render(
    ui: &mut Ui,
    id: egui::Id,
    selected_text: &str,
    style: Style,
    options: Options<'_>,
    menu_render: impl FnOnce(&mut Ui),
) -> Response {
    let response = render_trigger(
        ui,
        selected_text,
        &style,
        &options,
        Popup::is_id_open(ui.ctx(), id),
    );
    let rect = response.rect;
    super::menu_nav::trigger(ui, &response, id);
    // 8. Popup Menu logic
    Popup::menu(&response)
        .id(id)
        .frame(style.popup_frame)
        .align(style.popup_align)
        .close_behavior(options.popup_close_behavior)
        .gap(style.popup_gap)
        .show(|ui| {
            // The options are a listbox, as the combobox trigger says, not the
            // menu egui makes a `Popup::menu`.
            let popup = super::utils::area_node(ui, &[egui::UiKind::Menu]);
            ui.ctx().accesskit_node_builder(popup, |node| {
                node.set_role(egui::Role::ListBox);
            });
            // Match select box width exactly (accounting for frame border/margin)
            let inner_width = (rect.width()
                - style.popup_frame.inner_margin.sum().x
                - style.popup_frame.stroke.width * 2.0)
                .max(0.0);
            ui.set_width(inner_width);

            // The items scroll in this crate's scroll area, so the scrollbar matches the
            // other components.
            super::menu_nav::content(ui, &response, id, |ui| {
                super::scroll_area::render(
                    ui,
                    "select_items",
                    super::scroll_area::ScrollAxes::Vertical,
                    menu_render,
                    super::scroll_area::Style {
                        outer_frame: egui::Frame::NONE,
                        inner_frame: egui::Frame::NONE,
                        max_height: Some(style.popup_max_height),
                        min_height: None,
                        auto_shrink: [true, true],
                    },
                    Default::default(),
                );
            });
        });
    super::menu_nav::after(ui.ctx(), &response, id);

    response
}

/// Shared select-like trigger; the caller owns popup content and open state.
pub(crate) fn render_trigger(
    ui: &mut Ui,
    selected_text: &str,
    style: &Style,
    options: &Options<'_>,
    is_open: bool,
) -> Response {
    // 1. Allocate exact size
    let width = style.width.unwrap_or(ui.available_width());
    let size = egui::vec2(width, style.height);
    let sense = if options.disabled {
        Sense::hover()
    } else {
        Sense::click()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::Role::ComboBox);
        info.enabled = !options.disabled && ui.is_enabled();
        info.current_text_value = Some(selected_text.to_owned());
        info.label = options.aria_label.map(str::to_owned);
        info
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_expanded(is_open);
        // Like `aria-invalid`.
        if options.is_invalid {
            node.set_invalid(egui::accesskit::Invalid::True);
        }
    });

    // 2. Query popup open state

    // 4. Animation factors
    let is_hovered = response.hovered() && !options.disabled;
    let hover_factor = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), is_hovered, 0.15);
    let open_factor = ui
        .ctx()
        .animate_bool_with_time(response.id.with("open"), is_open, 0.15);

    let palette = &style.palette;
    // Disabled fades like a disabled egui Ui, as text_edit does.
    let mut painter = ui.painter().clone();
    if options.disabled {
        painter.multiply_opacity(ui.visuals().disabled_alpha());
    }

    // 5. Draw background
    let bg_color = if is_open {
        palette.focus_bg
    } else {
        Color32::from(
            egui::Rgba::from(palette.normal_bg) * (1.0 - hover_factor)
                + egui::Rgba::from(palette.hover_bg) * hover_factor,
        )
    };

    // 6. Draw border
    let stroke = if is_open {
        palette.focus(options.is_invalid)
    } else {
        palette.border(hover_factor, options.is_invalid)
    };

    painter.rect(
        rect,
        style.corner_radius,
        bg_color,
        stroke,
        egui::StrokeKind::Inside,
    );

    // 7. Draw content (Selected text + arrow_down icon)
    let text_color = if selected_text.is_empty() {
        palette.placeholder_color
    } else {
        palette.text_color
    };

    let display_text = if selected_text.is_empty() {
        options.placeholder
    } else {
        selected_text
    };

    // Layout text
    let font_family = crate::consts::FONT_MANAGER.default_egui_font_family(ui.ctx());
    let font_id = egui::FontId::new(style.text_size, font_family);
    let text_width =
        (rect.width() - style.padding_x * 2.0 - style.arrow_icon_size - style.gap).max(0.0);
    let mut job =
        egui::text::LayoutJob::simple(display_text.to_owned(), font_id, text_color, text_width);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = painter.layout_job(job);

    // Calculate text position (vertically centered, left aligned with padding)
    let text_pos = egui::pos2(
        rect.left() + style.padding_x,
        rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(text_pos, galley, text_color);

    // Draw Arrow Icon (aligned to right, with rotation animation when open)
    let arrow_color = style.arrow_icon_color;

    let arrow_size = style.arrow_icon_size;
    let arrow_center = egui::pos2(
        rect.right() - style.padding_x - arrow_size / 2.0,
        rect.center().y,
    );

    // Lucide's chevron-down in an `arrow_size` box: half the box wide, a quarter tall,
    // with its 2/24 stroke. Turned upside down while open.
    let rotation_angle = open_factor * std::f32::consts::PI;
    let cos = rotation_angle.cos();
    let sin = rotation_angle.sin();
    let rotate_point = |p: egui::Vec2| egui::vec2(p.x * cos - p.y * sin, p.x * sin + p.y * cos);

    let half_width = arrow_size / 4.0;
    let half_height = arrow_size / 8.0;
    let points = vec![
        arrow_center + rotate_point(egui::vec2(-half_width, -half_height)),
        arrow_center + rotate_point(egui::vec2(0.0, half_height)),
        arrow_center + rotate_point(egui::vec2(half_width, -half_height)),
    ];
    let stroke_width = (arrow_size / 12.0).max(1.0);
    let arrow_stroke = Stroke::new(stroke_width, arrow_color);
    // Round caps, as the icon's.
    painter.circle_filled(points[0], stroke_width / 2.0, arrow_color);
    painter.circle_filled(points[2], stroke_width / 2.0, arrow_color);
    painter.add(egui::Shape::line(points, arrow_stroke));

    focus::ring(ui, &response, rect, style.corner_radius, style.focus_ring);

    if options.disabled {
        response.on_hover_cursor(egui::CursorIcon::NotAllowed)
    } else {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

pub fn render_item(
    ui: &mut Ui,
    text: &str,
    selected: bool,
    style: &Style,
    theme: &Theme,
) -> Response {
    let item_height = (style.height - 4.0).max(22.0);
    let size = egui::vec2(ui.available_width(), item_height);

    // Allocate space for option
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::ListBoxOption, ui.is_enabled(), selected, text)
    });
    super::menu_nav::register(&response, selected);

    let is_hovered = response.hovered();

    // Draw background
    // A muted row under the pointer; the selected row is marked by its check.
    let bg_color = if is_hovered || response.has_focus() {
        theme.colors.gray.l0
    } else {
        Color32::TRANSPARENT
    };

    if bg_color != Color32::TRANSPARENT {
        // Match popup corner radius but slightly smaller or just use sm
        let corner_radius = CornerRadius::same(theme.corner_radius.md as u8);
        ui.painter().rect(
            rect,
            corner_radius,
            bg_color,
            Stroke::NONE,
            egui::StrokeKind::Inside,
        );
    }

    // Draw text
    let text_color = style.palette.text_color;

    let font_family = crate::consts::FONT_MANAGER.default_egui_font_family(ui.ctx());
    let font_id = egui::FontId::new(style.text_size, font_family);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id, text_color);

    let text_pos = egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(text_pos, galley, text_color);

    // Draw checkmark icon on the right if selected
    if selected {
        let checkmark_center = egui::pos2(rect.right() - style.padding_x, rect.center().y);
        let check_stroke = Stroke::new(1.5_f32, style.palette.text_color);
        ui.painter().line_segment(
            [
                checkmark_center + egui::vec2(-4.0, 0.0),
                checkmark_center + egui::vec2(-1.0, 3.0),
            ],
            check_stroke,
        );
        ui.painter().line_segment(
            [
                checkmark_center + egui::vec2(-1.0, 3.0),
                checkmark_center + egui::vec2(5.0, -3.0),
            ],
            check_stroke,
        );
    }

    focus::ring(
        ui,
        &response,
        rect,
        CornerRadius::same(theme.corner_radius.md as u8),
        style.focus_ring,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triggers_match_buttons_of_the_same_size() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        for (size, button) in [
            (SelectSize::Xs, theme.button.xs),
            (SelectSize::Sm, theme.button.sm),
            (SelectSize::Md, theme.button.md),
            (SelectSize::Lg, theme.button.lg),
        ] {
            let style = Style::new(&theme, None, size);
            assert_eq!(style.height, button.size);
            assert_eq!(style.padding_x, button.padding);
            assert_eq!(style.text_size, button.text_size);
            assert_eq!(style.arrow_icon_size, button.icon_size);
            assert_eq!(style.gap, button.gap);
        }
    }
}
