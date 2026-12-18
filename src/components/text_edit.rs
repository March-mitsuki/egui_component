use super::focus;
use egui::{Color32, CornerRadius, Stroke, StrokeKind, Ui};

use crate::{
    components::icon_button,
    consts::FONT_MANAGER,
    theme::{Color, InputPalette, TextEditSize, TextEditVariant, Theme},
};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum InputType {
    #[default]
    Text,
    Password,
}

#[derive(Clone)]
pub struct Style {
    pub padding_x: f32,
    pub height: f32,
    pub corner_radius: CornerRadius,
    pub text_size: f32,
    pub palette: InputPalette,
    /// 是否强制固定宽度（None = 占满可用宽度）
    pub width: Option<f32>,

    pub variant: TextEditVariant,
    /// The show/hide button of password inputs.
    pub password_toggle_style: icon_button::IconButtonStyle,
    /// Multiline only: the editor grows with its text up to this many rows,
    /// then scrolls inside its frame. `None` grows without limit. Defaults
    /// to 5; set it equal to `rows` for a fixed height like an HTML textarea.
    pub max_rows: Option<usize>,
}

pub const TEXT_EDIT_HEIGHT_XS: f32 = 24.0;
pub const TEXT_EDIT_HEIGHT_SM: f32 = 28.0;
pub const TEXT_EDIT_HEIGHT_MD: f32 = 32.0;
pub const TEXT_EDIT_HEIGHT_LG: f32 = 36.0;

impl Style {
    pub fn new(
        theme: &Theme,
        color: Option<Color>,
        size: TextEditSize,
        variant: TextEditVariant,
    ) -> Self {
        let (height, padding_x, text_size, corner_radius) = match size {
            TextEditSize::Xs => (
                TEXT_EDIT_HEIGHT_XS,
                8.0,
                12.0,
                CornerRadius::same(theme.corner_radius.md as u8),
            ),
            TextEditSize::Sm => (
                TEXT_EDIT_HEIGHT_SM,
                10.0,
                13.0,
                CornerRadius::same(theme.corner_radius.md as u8),
            ),
            TextEditSize::Md => (
                TEXT_EDIT_HEIGHT_MD,
                10.0,
                14.0,
                CornerRadius::same(theme.corner_radius.lg as u8),
            ),
            TextEditSize::Lg => (
                TEXT_EDIT_HEIGHT_LG,
                12.0,
                15.0,
                CornerRadius::same(theme.corner_radius.lg as u8),
            ),
        };

        // Flushed 变体不需要圆角和水平内边距
        let (corner_radius, padding_x) = if variant == TextEditVariant::Flushed {
            (CornerRadius::ZERO, 0.0)
        } else {
            (corner_radius, padding_x)
        };

        let button_size = match size {
            TextEditSize::Xs => crate::theme::ButtonSize::Xs,
            TextEditSize::Sm => crate::theme::ButtonSize::Xs,
            TextEditSize::Md => crate::theme::ButtonSize::Sm,
            TextEditSize::Lg => crate::theme::ButtonSize::Md,
        };
        let password_toggle_style = icon_button::IconButtonStyle::of(
            theme,
            crate::theme::ButtonVariant::Ghost,
            color,
            button_size,
        );

        let palette = match_text_edit_palette(theme, color, &variant);
        Self {
            height,
            padding_x,
            text_size,
            corner_radius,
            palette,
            width: None,
            variant,
            password_toggle_style,
            max_rows: Some(5),
        }
    }

    // ── Subtle 便捷构造 ──

    pub fn new_subtle_xs(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Xs, TextEditVariant::Subtle)
    }

    pub fn new_subtle_xs_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Xs,
            TextEditVariant::Subtle,
        )
    }

    pub fn new_subtle_sm(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Sm, TextEditVariant::Subtle)
    }

    pub fn new_subtle_sm_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Sm,
            TextEditVariant::Subtle,
        )
    }

    pub fn new_subtle_md(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Md, TextEditVariant::Subtle)
    }

    pub fn new_subtle_md_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Md,
            TextEditVariant::Subtle,
        )
    }

    pub fn new_subtle_lg(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Lg, TextEditVariant::Subtle)
    }

    pub fn new_subtle_lg_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Lg,
            TextEditVariant::Subtle,
        )
    }

    // ── Outline 便捷构造 ──

    pub fn new_outline_xs(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Xs, TextEditVariant::Outline)
    }

    pub fn new_outline_xs_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Xs,
            TextEditVariant::Outline,
        )
    }

    pub fn new_outline_sm(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Sm, TextEditVariant::Outline)
    }

    pub fn new_outline_sm_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Sm,
            TextEditVariant::Outline,
        )
    }

    pub fn new_outline_md(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Md, TextEditVariant::Outline)
    }

    pub fn new_outline_md_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Md,
            TextEditVariant::Outline,
        )
    }

    pub fn new_outline_lg(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Lg, TextEditVariant::Outline)
    }

    pub fn new_outline_lg_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Lg,
            TextEditVariant::Outline,
        )
    }

    // ── Flushed 便捷构造 ──

    pub fn new_flushed_xs(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Xs, TextEditVariant::Flushed)
    }

    pub fn new_flushed_xs_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Xs,
            TextEditVariant::Flushed,
        )
    }

    pub fn new_flushed_sm(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Sm, TextEditVariant::Flushed)
    }

    pub fn new_flushed_sm_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Sm,
            TextEditVariant::Flushed,
        )
    }

    pub fn new_flushed_md(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Md, TextEditVariant::Flushed)
    }

    pub fn new_flushed_md_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Md,
            TextEditVariant::Flushed,
        )
    }

    pub fn new_flushed_lg(theme: &Theme) -> Self {
        Self::new(theme, None, TextEditSize::Lg, TextEditVariant::Flushed)
    }

    pub fn new_flushed_lg_color(theme: &Theme, color: Color) -> Self {
        Self::new(
            theme,
            Some(color),
            TextEditSize::Lg,
            TextEditVariant::Flushed,
        )
    }

    // ── Builder setters ──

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

    pub fn palette(mut self, palette: InputPalette) -> Self {
        self.palette = palette;
        self
    }

    /// See [`Style::max_rows`].
    pub fn max_rows(mut self, max_rows: Option<usize>) -> Self {
        self.max_rows = max_rows;
        self
    }

    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }
}

/// Behavior and content of [`render`], separate from visual
/// styling.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// Shown while the input is empty. Defaults to none.
    pub placeholder: &'a str,
    /// Single-line only: `InputType::Password` hides the text and adds a visibility toggle.
    pub input_type: InputType,
    /// Disable focus and interaction for the entire input.
    pub disabled: bool,
    /// Allow selection and copying while preventing edits.
    pub read_only: bool,
    /// Draws the invalid border, e.g. after failed validation, and marks the
    /// input invalid for screen readers, like `aria-invalid`.
    pub is_invalid: bool,
    /// Accessible name of the password visibility toggle. Defaults to
    /// "Show password"; the pressed state tells whether it is visible.
    pub password_toggle_aria_label: &'a str,
    /// Screen-reader name of the input, like `aria-label`; never drawn. `None` (default)
    /// leaves the name to a [`field`](super::field) label, if any. The placeholder is
    /// not a name: it disappears once there is text.
    pub aria_label: Option<&'a str>,
    /// `Some(rows)` makes a multiline input, like a textarea: it shows at least `rows`
    /// rows and grows with its text up to [`Style::max_rows`], then scrolls inside its
    /// frame. `None` (default) is a single-line input.
    pub multiline: Option<usize>,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            placeholder: "",
            input_type: InputType::Text,
            disabled: false,
            read_only: false,
            is_invalid: false,
            password_toggle_aria_label: "Show password",
            aria_label: None,
            multiline: None,
        }
    }
}
impl<'a> Options<'a> {
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    pub fn input_type(mut self, input_type: InputType) -> Self {
        self.input_type = input_type;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    /// Localize the password toggle's accessible name.
    pub fn password_toggle_aria_label(mut self, label: &'a str) -> Self {
        self.password_toggle_aria_label = label;
        self
    }

    /// Name the input for screen readers when no visible label names it, e.g.
    /// "Search".
    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }

    /// Make a multiline input showing at least `rows` rows.
    pub fn multiline(mut self, rows: usize) -> Self {
        self.multiline = Some(rows);
        self
    }
}

/// Gives the editor `options.aria_label` as its accessible name, and marks it
/// invalid with `options.is_invalid`.
fn set_accessibility(ui: &Ui, response: &egui::Response, options: &Options<'_>) {
    // An empty label would take precedence over a field's `labelled_by`.
    let label = options.aria_label.filter(|label| !label.is_empty());
    if label.is_none() && !options.is_invalid {
        return;
    }
    ui.ctx().accesskit_node_builder(response.id, |node| {
        if let Some(label) = label {
            node.set_label(label);
        }
        if options.is_invalid {
            node.set_invalid(egui::accesskit::Invalid::True);
        }
    });
}

/// A text input, single-line by default or multiline with [`Options::multiline`].
/// Styles stay local to this editor. Uses egui's text editing engine for selection,
/// clipboard, undo, and IME.
pub fn render(
    ui: &mut Ui,
    text: &mut String,
    style: Style,
    options: Options<'_>,
) -> egui::Response {
    if let Some(rows) = options.multiline {
        return render_multiline(ui, text, rows, style, options);
    }
    ui.add_enabled_ui(!options.disabled, |ui| {
        render_singleline(ui, text, style, options)
    })
    .inner
}

fn render_singleline(
    ui: &mut Ui,
    text: &mut String,
    style: Style,
    options: Options<'_>,
) -> egui::Response {
    let font_id = egui::FontId::new(
        style.text_size,
        FONT_MANAGER.default_egui_font_family(ui.ctx()),
    );
    let width = style.width.unwrap_or_else(|| ui.available_width());
    let (id, rect) = ui.allocate_space(egui::vec2(width, style.height));
    let background = ui.painter().add(egui::Shape::Noop);

    let mut editor_rect = rect;
    let password = options.input_type == InputType::Password;
    let visibility_id = id.with("password_visible");
    let mut password_visible = false;
    let mut icon_rect = egui::Rect::NOTHING;
    if password {
        password_visible = ui.data(|data| data.get_temp(visibility_id).unwrap_or(false));
        let icon_right = rect.right() - style.padding_x;
        let icon_left = icon_right - style.password_toggle_style.width;
        icon_rect = egui::Rect::from_min_max(
            egui::pos2(icon_left, rect.top()),
            egui::pos2(icon_right, rect.bottom()),
        );
        editor_rect.set_right((icon_left - 4.0).max(rect.left()));
    }

    let mut editor_ui = ui.new_child(
        egui::UiBuilder::new()
            .id_salt("singleline")
            .max_rect(editor_rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    editor_ui.shrink_clip_rect(editor_rect);
    let enabled = editor_ui.is_enabled();
    let visuals = editor_ui.visuals_mut();
    visuals.text_cursor.stroke = style.palette.focus_stroke;
    visuals.selection.bg_fill = style.palette.focus_stroke.color.gamma_multiply(0.25);

    let hint = egui::RichText::new(options.placeholder)
        .font(font_id.clone())
        .color(style.palette.placeholder_color);
    let mut read_only_text;
    let buffer: &mut dyn egui::TextBuffer = if options.read_only {
        read_only_text = text.as_str();
        &mut read_only_text
    } else {
        text
    };
    let mut response = editor_ui.add(
        egui::TextEdit::singleline(buffer)
            .id(id)
            .interactive(enabled)
            .password(password && !password_visible)
            .font(font_id)
            .text_color(style.palette.text_color)
            .hint_text(hint)
            .frame(egui::Frame::new().inner_margin(egui::Margin {
                left: style.padding_x.round() as i8,
                right: if password {
                    0
                } else {
                    style.padding_x.round() as i8
                },
                ..egui::Margin::ZERO
            }))
            .desired_width(editor_rect.width())
            .min_size(editor_rect.size())
            .align(egui::Align2::LEFT_CENTER),
    );
    set_accessibility(ui, &response, &options);

    // Render the toggle after the input so Tab order is input -> toggle.
    let mut toggle_hovered = false;
    if password {
        let icon = if password_visible {
            crate::icon::ICONS.eye.clone()
        } else {
            crate::icon::ICONS.eye_slash.clone()
        };
        let mut button_ui = ui.new_child(
            egui::UiBuilder::new()
                .id_salt("password_toggle")
                .max_rect(icon_rect)
                .layout(egui::Layout::centered_and_justified(
                    egui::Direction::LeftToRight,
                )),
        );
        let toggle = button_ui
            .add(
                icon_button::IconButton::new(icon, options.password_toggle_aria_label)
                    .style(style.password_toggle_style),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        // A toggle button: pressed while the password is visible.
        toggle.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::Role::Button,
                toggle.enabled(),
                password_visible,
                options.password_toggle_aria_label,
            )
        });
        toggle_hovered = toggle.hovered();
        if toggle.clicked() {
            // Takes effect on the repaint that follows the click.
            ui.data_mut(|data| data.insert_temp(visibility_id, !password_visible));
            ui.ctx().request_repaint();
        }
        // Pointer users keep typing in the input; keyboard users stay on the toggle.
        if toggle.is_pointer_button_down_on() || toggle.clicked_by(egui::PointerButton::Primary) {
            response.request_focus();
        }
    }

    let hover = ui.ctx().animate_bool_with_time(
        id.with("hover"),
        enabled && (response.hovered() || toggle_hovered),
        0.15,
    );
    let focus = ui
        .ctx()
        .animate_bool_with_time(id.with("focus"), focus::focused(&response), 0.15);
    if style.variant != TextEditVariant::Flushed {
        let (target, amount) = if focus > 0.01 {
            (style.palette.focus_fill, focus)
        } else {
            (style.palette.hover_fill, hover)
        };
        let fill = Color32::from(
            egui::Rgba::from(style.palette.fill) * (1.0 - amount)
                + egui::Rgba::from(target) * amount,
        );
        ui.painter().set(
            background,
            egui::Shape::rect_filled(rect, style.corner_radius, fill),
        );
        ui.painter().rect_stroke(
            rect,
            style.corner_radius,
            style.palette.border(hover, options.is_invalid),
            StrokeKind::Inside,
        );
    }
    paint_focus(ui, &response, rect, &style, hover, options.is_invalid);

    response.rect = rect;
    response
}

/// Draws the border that depends on hover or focus: the flushed underline,
/// or the focus ring of the other variants.
fn paint_focus(
    ui: &Ui,
    response: &egui::Response,
    rect: egui::Rect,
    style: &Style,
    hover: f32,
    invalid: bool,
) {
    let focused = focus::focused(response);
    if style.variant == TextEditVariant::Flushed {
        let stroke = if focused {
            style.palette.focus(invalid)
        } else {
            style.palette.border(hover, invalid)
        };
        let y = rect.bottom() - stroke.width / 2.0;
        ui.painter().hline(rect.x_range(), y, stroke);
    } else if focused {
        let stroke = style.palette.focus(invalid);
        focus::draw_ring(
            ui,
            rect,
            style.corner_radius,
            crate::theme::FocusRing {
                color: stroke.color,
                width: stroke.width,
            },
        );
    }
}

pub fn match_text_edit_palette(
    theme: &Theme,
    color: Option<Color>,
    variant: &TextEditVariant,
) -> InputPalette {
    // The focused border is the focus indicator: theme width, and the
    // control's own color when one is given.
    let focus_stroke = Stroke::new(
        theme.focus_ring.width,
        color.map_or(theme.focus_ring.color, |c| c.normal()),
    );
    let invalid_stroke = Stroke::new(1.0_f32, theme.colors.red.normal());

    let border = super::utils::control_border(theme);
    let placeholder_color = super::utils::muted_text(theme);
    match variant {
        TextEditVariant::Subtle => {
            // 有底色填充，无边框，focus 时出现 focus ring
            InputPalette {
                fill: theme.colors.gray.l0,
                hover_fill: theme.colors.gray.l1,
                focus_fill: theme.colors.gray.l0,
                text_color: theme.colors.fg.base,
                placeholder_color,
                border_stroke: Stroke::new(1.0_f32, Color32::TRANSPARENT),
                hover_stroke: Stroke::new(1.0_f32, Color32::TRANSPARENT),
                focus_stroke,
                invalid_stroke,
            }
        }
        TextEditVariant::Outline => {
            // 页面底色，安静的边框，focus 时边框变为 focus color
            InputPalette {
                fill: Color32::TRANSPARENT,
                hover_fill: Color32::TRANSPARENT,
                focus_fill: Color32::TRANSPARENT,
                text_color: theme.colors.fg.base,
                placeholder_color,
                border_stroke: Stroke::new(1.0_f32, border),
                hover_stroke: Stroke::new(1.0_f32, theme.colors.gray.l3),
                focus_stroke,
                invalid_stroke,
            }
        }
        TextEditVariant::Flushed => {
            // 透明背景，只有底部边线，focus 时底线变为 focus color
            InputPalette {
                fill: Color32::TRANSPARENT,
                hover_fill: Color32::TRANSPARENT,
                focus_fill: Color32::TRANSPARENT,
                text_color: theme.colors.fg.base,
                placeholder_color,
                border_stroke: Stroke::new(1.0_f32, border),
                hover_stroke: Stroke::new(1.0_f32, theme.colors.gray.l3),
                focus_stroke,
                invalid_stroke,
            }
        }
    }
}

/// The multiline input: shows at least `rows` rows and grows with its text up to
/// [`Style::max_rows`], then scrolls inside its frame, which keeps the border and focus
/// ring in place.
fn render_multiline(
    ui: &mut Ui,
    text: &mut String,
    rows: usize,
    style: Style,
    options: Options<'_>,
) -> egui::Response {
    ui.add_enabled_ui(!options.disabled, |ui| {
        let font_id = egui::FontId::new(
            style.text_size,
            FONT_MANAGER.default_egui_font_family(ui.ctx()),
        );
        // egui lays out the hint separately from the editable text.
        let hint = egui::RichText::new(options.placeholder).font(font_id.clone());
        let visuals = ui.visuals_mut();
        visuals.override_text_color = Some(style.palette.text_color);
        visuals.weak_text_color = Some(style.palette.placeholder_color);
        visuals.text_cursor.stroke = style.palette.focus_stroke;
        visuals.selection.bg_fill = style.palette.focus_stroke.color.gamma_multiply(0.25);
        super::scroll_area::set_style(ui.style_mut());

        let flushed = style.variant == TextEditVariant::Flushed;
        let frame = egui::Frame::new()
            .fill(style.palette.fill)
            .corner_radius(style.corner_radius)
            .inner_margin(egui::Margin::symmetric(4, 2))
            // Reserves the border's width; the border itself is painted below,
            // once hover is known.
            .stroke(if flushed {
                Stroke::NONE
            } else {
                Stroke::new(style.palette.border_stroke.width, Color32::TRANSPARENT)
            });
        let mut read_only_text;
        let buffer: &mut dyn egui::TextBuffer = if options.read_only {
            read_only_text = text.as_str();
            &mut read_only_text
        } else {
            text
        };
        let row_height = ui.fonts_mut(|fonts| fonts.row_height(&font_id));
        let width = style.width.unwrap_or(ui.available_width());
        let editor = egui::TextEdit::multiline(buffer)
            .interactive(ui.is_enabled())
            .frame(egui::Frame::NONE)
            .font(font_id)
            .text_color(style.palette.text_color)
            .hint_text(hint)
            .desired_rows(rows);
        let framed = frame.show(ui, |ui| {
            ui.set_width(width - frame.total_margin().sum().x);
            match style.max_rows {
                Some(max_rows) => {
                    let max_height = row_height * max_rows.max(rows).max(1) as f32;
                    // Size from the row limit, not from the space left in the parent:
                    // inside a long scrolled page that would collapse to egui's 64pt default.
                    egui::ScrollArea::vertical()
                        .max_height(max_height)
                        .min_scrolled_height(max_height)
                        .auto_shrink([false, true])
                        .stick_to_bottom(false)
                        .show(ui, |ui| {
                            let width = ui.available_width();
                            ui.add(editor.desired_width(width))
                        })
                        .inner
                }
                None => {
                    let width = ui.available_width();
                    ui.add(editor.desired_width(width))
                }
            }
        });
        let response = framed.inner;
        set_accessibility(ui, &response, &options);
        let rect = framed.response.rect;
        // Clicks on the frame's padding or scrollbar gutter focus the editor,
        // like an HTML textarea, without adding a Tab stop.
        if ui.is_enabled()
            && !response.has_focus()
            && ui.input(|i| i.pointer.primary_clicked())
            && ui.rect_contains_pointer(rect)
            && !ui.rect_contains_pointer(response.rect)
        {
            response.request_focus();
        }
        let hover = ui.ctx().animate_bool_with_time(
            response.id.with("hover"),
            ui.is_enabled() && ui.rect_contains_pointer(rect),
            0.15,
        );
        if !flushed {
            ui.painter().rect_stroke(
                rect,
                style.corner_radius,
                style.palette.border(hover, options.is_invalid),
                StrokeKind::Inside,
            );
        }
        paint_focus(ui, &response, rect, &style, hover, options.is_invalid);
        response
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_modes_control_editing_and_interaction() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();

        for multiline in [false, true] {
            let ctx = egui::Context::default();
            let mut text = String::new();
            for (read_only, disabled, input, expected) in [
                (false, false, "", ""),
                (false, false, "a", "a"),
                (true, false, "b", "a"),
                (true, true, "c", "a"),
                (false, false, "", "a"),
                (false, false, "d", "ad"),
            ] {
                let style = Style::new_outline_md(&theme.light);
                let options = Options::default().read_only(read_only).disabled(disabled);
                let events = if input.is_empty() {
                    vec![]
                } else {
                    vec![egui::Event::Text(input.into())]
                };
                ctx.run_ui(
                    egui::RawInput {
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        let response = if multiline {
                            render_multiline(ui, &mut text, 4, style.clone(), options)
                        } else {
                            render(ui, &mut text, style.clone(), options)
                        };
                        assert_eq!(response.enabled(), !disabled);
                        assert_eq!(response.sense.is_focusable(), !disabled);
                        if !disabled {
                            response.request_focus();
                        }
                    },
                )
                .textures_delta
                .clear();
                assert_eq!(text, expected);
            }
        }
    }

    #[test]
    fn singleline_accepts_native_ime_composition() {
        let ctx = egui::Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let style = Style::new_outline_md(&theme.light).width(Some(200.0));
        let mut text = String::new();

        for events in [
            vec![],
            vec![],
            vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "に".into(),
                active_range_chars: None,
            })],
            vec![egui::Event::Ime(egui::ImeEvent::Commit("日本".into()))],
        ] {
            ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let response = render(ui, &mut text, style.clone(), Options::default());
                    response.request_focus();
                    assert_eq!(response.rect.size(), egui::vec2(200.0, style.height));
                },
            )
            .textures_delta
            .clear();
        }
        assert_eq!(text, "日本");
    }

    #[test]
    fn multiline_placeholder_uses_editor_font_for_cjk() {
        let ctx = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        let cjk = include_bytes!("../../examples/assets/font-fixtures/GalleryCJK-Test.ttc");
        let mut font = egui::FontData::from_static(cjk);
        font.index = 1;
        let font_name = "test-cjk".to_owned();
        fonts.font_data.insert(font_name.clone(), font.into());
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .push(font_name);
        ctx.set_fonts(fonts);

        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let style = Style::new_outline_md(&theme.light);
        let options = Options::default().placeholder("中");
        let expected = egui::FontId::proportional(style.text_size);
        let mut output = ctx.run_ui(Default::default(), |ui| {
            ui.style_mut().override_font_id = Some(egui::FontId::monospace(20.0));
            assert!(ui.fonts_mut(|fonts| fonts.has_glyph(&expected, '中')));
            render_multiline(ui, &mut String::new(), 4, style.clone(), options);
        });
        output.textures_delta.clear();

        let hint = output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == "中" => Some(&text.galley),
            _ => None,
        });
        assert_eq!(hint.unwrap().job.sections[0].format.font_id, expected);
    }

    #[test]
    fn invalid_border_replaces_the_hover_border_and_tints_the_focus() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let palette = Style::new_outline_md(&theme.light).palette;
        let red = palette.invalid_stroke;
        assert_ne!(red, palette.border_stroke);
        for hover in [0.0, 1.0] {
            assert_eq!(
                palette.border(hover, true),
                red,
                "hover keeps the invalid border"
            );
        }
        assert_eq!(palette.border(1.0, false), palette.hover_stroke);
        assert_eq!(palette.focus(false), palette.focus_stroke);
        assert_eq!(
            palette.focus(true),
            Stroke::new(palette.focus_stroke.width, red.color)
        );

        // Both editors paint the invalid border.
        for multiline in [false, true] {
            let ctx = egui::Context::default();
            let mut output = ctx.run_ui(Default::default(), |ui| {
                let style = Style::new_outline_md(&theme.light);
                let options = Options::default().is_invalid(true);
                if multiline {
                    render_multiline(ui, &mut String::new(), 3, style, options);
                } else {
                    render(ui, &mut String::new(), style, options);
                }
            });
            output.textures_delta.clear();
            let painted = output
                .shapes
                .iter()
                .any(|shape| matches!(&shape.shape, egui::Shape::Rect(r) if r.stroke == red));
            assert!(painted, "multiline: {multiline}");
        }
    }

    #[test]
    fn password_tab_order_is_input_then_toggle_and_pointer_keeps_input_focus() {
        use egui::{Event, Key, Modifiers, PointerButton};
        let ctx = egui::Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let style = Style::new_outline_md(&theme.light).width(Some(200.0));
        let password = Options::default().input_type(InputType::Password);
        let (mut secret, mut next) = (String::new(), String::new());
        let tab = || Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        // Returns (password id, next id, focused id, password rect).
        let mut run = |events: Vec<Event>, focus_password: bool| {
            let mut out = None;
            ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let a = render(ui, &mut secret, style.clone(), password);
                    let b = render(ui, &mut next, style.clone(), Options::default());
                    if focus_password {
                        a.request_focus();
                    }
                    out = Some((a.id, b.id, a.rect));
                },
            )
            .textures_delta
            .clear();
            let (a, b, rect) = out.unwrap();
            (a, b, ctx.memory(|m| m.focused()), rect)
        };
        let (a, _, focused, rect) = run(vec![], true);
        assert_eq!(focused, Some(a));
        let (a, b, focused, _) = run(vec![tab()], false);
        let toggle = focused.expect("Tab from the input lands on the toggle");
        assert!(toggle != a && toggle != b);
        let (_, b, focused, _) = run(vec![tab()], false);
        assert_eq!(
            focused,
            Some(b),
            "Tab from the toggle goes to the next input"
        );

        // A pointer click on the toggle reveals the password and keeps input focus.
        let pos = egui::pos2(rect.right() - 16.0, rect.center().y);
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        for events in [
            vec![Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
            vec![],
        ] {
            run(events, false);
        }
        let (a, _, focused, _) = run(vec![], false);
        assert_eq!(focused, Some(a));
        assert!(ctx.data(|d| d.get_temp::<bool>(a.with("password_visible"))) == Some(true));
    }

    #[test]
    fn multiline_grows_to_max_rows_then_scrolls_inside_to_the_cursor() {
        use egui::{Event, Key, Modifiers};
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let mut text = (1..=20)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        // Returns (frame rect, editor rect).
        let frame = |ctx: &egui::Context, events, max_rows, text: &mut String, focus| {
            let style = Style::new_outline_md(&theme.light)
                .width(Some(200.0))
                .max_rows(max_rows);
            let mut rects = None;
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                let scope =
                    ui.scope(|ui| render_multiline(ui, text, 2, style.clone(), Options::default()));
                if focus {
                    scope.inner.request_focus();
                }
                rects = Some((scope.response.rect, scope.inner.rect));
            })
            .textures_delta
            .clear();
            rects.unwrap()
        };
        let row = Style::new_outline_md(&theme.light).text_size;

        let ctx = egui::Context::default();
        let (unbounded, _) = frame(&ctx, vec![], None, &mut text, false);
        assert!(unbounded.height() > 20.0 * row, "None grows with the text");

        let ctx = egui::Context::default();
        let (short, _) = frame(&ctx, vec![], Some(5), &mut "a".to_owned(), false);
        let (capped, editor) = frame(&ctx, vec![], Some(5), &mut text, true);
        assert!(capped.height() > short.height(), "grows from `rows`");
        assert!(capped.height() < 7.0 * row, "stops at max_rows");
        assert!(editor.top() > capped.top(), "starts at the top");

        let end = Event::Key {
            key: Key::End,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::CTRL,
        };
        frame(
            &ctx,
            vec![end, Event::Text("!".into())],
            Some(5),
            &mut text,
            false,
        );
        assert!(text.ends_with("20!"));
        // egui animates the scroll to the cursor.
        let (mut after, mut editor) = (capped, capped);
        for _ in 0..120 {
            (after, editor) = frame(&ctx, vec![], Some(5), &mut text, false);
        }
        assert_eq!(after.height(), capped.height(), "the frame does not grow");
        assert!(
            (editor.bottom() - after.bottom()).abs() < 4.0,
            "scrolled to the cursor on the last line: {editor:?} in {after:?}"
        );
    }

    #[test]
    fn multiline_keeps_its_rows_when_little_parent_space_remains() {
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let style = Style::new_outline_md(&theme.light).max_rows(Some(12));
        let row = style.text_size;
        let mut text = (1..=10)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let ctx = egui::Context::default();
        let mut height = 0.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(600.0, 500.0),
            )),
            ..Default::default()
        };
        ctx.run_ui(input, |ui| {
            crate::components::scroll_area::render(
                ui,
                "page",
                crate::components::scroll_area::ScrollAxes::Vertical,
                |ui| {
                    // Far down a long page, the remaining viewport height is tiny,
                    // and columns cap their height to it.
                    ui.add_space(ui.available_height() - 10.0);
                    ui.columns(2, |columns| {
                        // Measure the visible frame, not the scrolled text inside it.
                        height = columns[0]
                            .scope(|ui| {
                                render_multiline(
                                    ui,
                                    &mut text,
                                    10,
                                    style.clone(),
                                    Options::default(),
                                )
                            })
                            .response
                            .rect
                            .height();
                    });
                },
                crate::components::scroll_area::Style::new(&theme.light),
                Default::default(),
            );
        })
        .textures_delta
        .clear();
        assert!(height > 9.0 * row, "shows its rows, got {height}");
    }
}
