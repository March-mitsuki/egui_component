//! A select: a trigger showing the chosen text, opening a popup list of
//! [`SelectItem`]s, like egui's `ComboBox`.
use super::focus;
use egui::{
    Color32, CornerRadius, Id, InnerResponse, Popup, PopupCloseBehavior, Response, Sense, Stroke,
    Ui, Widget,
};

use crate::theme::{Color, FocusRing, InputPalette, SelectSize, Theme};

/// How a [`Select`] and its [`SelectItem`]s look.
#[derive(Clone, Debug, PartialEq)]
pub struct SelectStyle {
    pub focus_ring: FocusRing,
    /// Height of the trigger, or more when the text and `inner_margin` need it.
    pub min_height: f32,
    /// Space between the trigger's edge and its content; top and bottom count only when
    /// they make it taller than `min_height`.
    pub inner_margin: egui::Margin,
    pub corner_radius: CornerRadius,
    /// The trigger's and the items' font; the button size's, `Regular` weight.
    pub font: crate::font::Font,
    pub icon_size: f32,
    pub icon_spacing: f32,
    /// Trigger width; `None` fills the available width.
    pub width: Option<f32>,

    /// Trigger colors; "focus" is the open popup. `text_color` also draws the items
    /// and the selected item's check.
    pub palette: InputPalette,

    pub arrow_icon_size: f32,
    pub arrow_icon_color: Color32,

    pub popup_align: egui::RectAlign,
    pub popup_gap: f32,
    pub popup_frame: egui::Frame,
    pub popup_max_height: f32,

    /// Fill of the item under the pointer or keyboard focus.
    pub item_hover_fill: Color32,
    pub item_corner_radius: CornerRadius,
}

style_builder! {
    /// The theme's select at `size`, the same size as a button of that size. `color`
    /// draws the open border; `None` is the primary color.
    SelectStyle => SelectStyleBuilder {
        /// Which size; `SelectSize::Md` unless set.
        size: SelectSize = SelectSize::Md,
        ? /// A color scale from the theme, such as `colors.red`, or `None`; without one it uses the foreground and grays.
        color: Color,
        ~ /// The font to draw with, as [`set_default`](crate::font::set_default) names
        /// one; the default fonts unless set.
        font_family: std::borrow::Cow<'static, str>,
    }
    |theme, b| {
        let mut style = SelectStyle::of(theme, b.color, b.size);
        style.font.family = b.font_family;
        style
    }
}

impl SelectStyle {
    pub(crate) fn of(theme: &Theme, color: Option<Color>, size: SelectSize) -> Self {
        // The same sizes as a button of the same size, as shadcn/ui's select trigger.
        let (button, radius) = match size {
            SelectSize::Xs => (theme.button.xs, theme.corner_radius.md),
            SelectSize::Sm => (theme.button.sm, theme.corner_radius.md),
            SelectSize::Md => (theme.button.md, theme.corner_radius.lg),
            SelectSize::Lg => (theme.button.lg, theme.corner_radius.lg),
        };
        let focus_color = color.unwrap_or(theme.colors.primary).normal();

        Self {
            focus_ring: theme.focus_ring,
            min_height: button.min_height,
            inner_margin: button.inner_margin,
            corner_radius: CornerRadius::same(radius as u8),
            font: crate::font::Font::new(button.text_size, crate::font::FontWeight::Regular),
            icon_size: button.icon_size,
            icon_spacing: button.icon_spacing,
            width: None,

            // Like an outline text_edit: the page's background in a quiet border.
            palette: InputPalette {
                fill: Color32::TRANSPARENT,
                hover_fill: theme.colors.gray.l0,
                focus_fill: Color32::TRANSPARENT,
                text_color: theme.colors.fg.base,
                hint_text_color: super::utils::muted_text(theme),
                stroke: Stroke::new(1.0_f32, super::utils::control_border(theme)),
                hover_stroke: Stroke::new(1.0_f32, super::utils::control_border(theme)),
                focus_stroke: Stroke::new(1.5_f32, focus_color),
                invalid_stroke: Stroke::new(1.0_f32, theme.colors.red.normal()),
            },

            arrow_icon_size: button.icon_size,
            arrow_icon_color: super::utils::muted_text(theme),

            popup_align: egui::RectAlign::BOTTOM_START,
            popup_gap: 4.0,
            popup_frame: super::utils::popover_frame(theme),
            popup_max_height: 200.0,

            item_hover_fill: theme.colors.gray.l0,
            item_corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
        }
    }
}

/// Where a [`Select`] hands its style to the [`SelectItem`]s inside its popup.
fn item_style_id() -> Id {
    Id::unique("egui_component/select_item_style")
}

/// A select, like egui's `ComboBox`: a trigger showing `selected_text` that opens a
/// list. Fill the list with [`SelectItem`]s in `show`'s closure. Disable it with
/// `ui.add_enabled_ui`.
///
/// ```ignore
/// Select::new("fruit", fruit.as_str()).show(ui, |ui| {
///     for option in ["Apple", "Pear"] {
///         if ui.add(SelectItem::new(option, fruit == option)).clicked() {
///             fruit = option.to_owned();
///         }
///     }
/// });
/// ```
#[must_use = "show it with `.show(ui, |ui| ..)`"]
pub struct Select {
    id_salt: egui::IdSalt,
    selected_text: String,
    style: Option<SelectStyle>,
    placeholder: String,
    invalid: bool,
    close_behavior: PopupCloseBehavior,
    aria_label: Option<String>,
}

impl Select {
    /// `id_salt` tells selects apart, like `ComboBox::from_id_salt`. An empty
    /// `selected_text` shows the placeholder.
    pub fn new(id_salt: impl egui::AsIdSalt, selected_text: impl Into<String>) -> Self {
        Self {
            id_salt: egui::IdSalt::new(id_salt),
            selected_text: selected_text.into(),
            style: None,
            placeholder: "Select...".to_owned(),
            invalid: false,
            close_behavior: PopupCloseBehavior::CloseOnClick,
            aria_label: None,
        }
    }

    /// Defaults to `SelectStyle::builder().build(ui)` with no color at [`SelectSize::Md`].
    pub fn style(mut self, style: SelectStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Shown while nothing is selected. Defaults to "Select...".
    pub fn hint_text(mut self, hint_text: impl Into<String>) -> Self {
        self.placeholder = hint_text.into();
        self
    }

    /// Draws the invalid border, e.g. after failed validation.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// When the popup closes. Defaults to `CloseOnClick`.
    pub fn close_behavior(mut self, behavior: PopupCloseBehavior) -> Self {
        self.close_behavior = behavior;
        self
    }

    /// Screen-reader name, like `aria-label`; never drawn. Without one the name is
    /// left to a [`Field`](super::field::Field) label, if any. The selected text
    /// stays its value.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// The popup's id, for `egui::Popup::is_id_open` and the like.
    pub fn popup_id(ui: &Ui, id_salt: impl egui::AsIdSalt) -> Id {
        ui.make_persistent_id(egui::IdSalt::new(id_salt))
    }

    /// Draws the trigger and, while open, the popup with `add_contents`, whose
    /// result is `Some` while it is open.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<Option<R>> {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| SelectStyle::builder().build(ui));
        let id = ui.make_persistent_id(self.id_salt);
        let response = render_trigger(
            ui,
            &self.selected_text,
            &style,
            &Trigger {
                placeholder: &self.placeholder,
                invalid: self.invalid,
                aria_label: self.aria_label.as_deref(),
            },
            Popup::is_id_open(ui.ctx(), id),
        );
        let rect = response.rect;
        super::menu_nav::trigger(ui, &response, id);
        let inner = Popup::menu(&response)
            .id(id)
            .frame(style.popup_frame)
            .align(style.popup_align)
            .close_behavior(self.close_behavior)
            .gap(style.popup_gap)
            .show(|ui| {
                // The options are a listbox, as the combobox trigger says, not the
                // menu egui makes a `Popup::menu`.
                let popup = super::utils::area_node(ui, &[egui::UiKind::Menu]);
                ui.ctx().accesskit_node_builder(popup, |node| {
                    node.set_role(egui::Role::ListBox);
                });
                // Match the trigger's width exactly (less the frame's margin and border).
                let inner_width = (rect.width()
                    - style.popup_frame.inner_margin.sum().x
                    - style.popup_frame.stroke.width * 2.0)
                    .max(0.0);
                ui.set_width(inner_width);

                // Items take this select's style; restore an outer select's after.
                let outer = ui.data_mut(|d| {
                    let outer = d.get_temp::<SelectStyle>(item_style_id());
                    d.insert_temp(item_style_id(), style.clone());
                    outer
                });
                let mut inner = None;
                // The items scroll in this crate's scroll area, so the scrollbar matches
                // the other components.
                super::menu_nav::content(ui, &response, id, |ui| {
                    super::scroll_area::ScrollArea::vertical()
                        .id_salt("select_items")
                        .max_height(style.popup_max_height)
                        .show(ui, |ui| inner = Some(add_contents(ui)));
                });
                ui.data_mut(|d| match outer {
                    Some(outer) => {
                        d.insert_temp(item_style_id(), outer);
                    }
                    None => d.remove::<SelectStyle>(item_style_id()),
                });
                inner
            })
            .and_then(|r| r.inner);
        super::menu_nav::after(ui.ctx(), &response, id);

        InnerResponse::new(inner, response)
    }
}

/// What a trigger shows besides its text.
pub(crate) struct Trigger<'a> {
    pub placeholder: &'a str,
    pub invalid: bool,
    pub aria_label: Option<&'a str>,
}

/// Shared select-like trigger; the caller owns popup content and open state. A
/// disabled `ui` disables and fades it.
pub(crate) fn render_trigger(
    ui: &mut Ui,
    selected_text: &str,
    style: &SelectStyle,
    options: &Trigger<'_>,
    is_open: bool,
) -> Response {
    // 1. Allocate exact size
    let width = style.width.unwrap_or(ui.available_width());
    let font_id = style.font.font_id(ui.ctx());
    let row_height = ui.ctx().fonts_mut(|f| f.row_height(&font_id));
    let height = style
        .min_height
        .max(row_height + style.inner_margin.sum().y);
    let size = egui::vec2(width, height);
    let enabled = ui.is_enabled();
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::new(egui::Role::ComboBox);
        info.enabled = enabled;
        info.current_text_value = Some(selected_text.to_owned());
        info.label = options.aria_label.map(str::to_owned);
        info
    });
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_expanded(is_open);
        // Like `aria-invalid`.
        if options.invalid {
            node.set_invalid(egui::accesskit::Invalid::True);
        }
    });

    let is_hovered = response.hovered() && enabled;
    let hover_factor = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), is_hovered, 0.15);
    let open_factor = ui
        .ctx()
        .animate_bool_with_time(response.id.with("open"), is_open, 0.15);

    let palette = &style.palette;
    // A disabled Ui's painter already fades.
    let painter = ui.painter().clone();

    // 5. Draw background
    let bg_color = if is_open {
        palette.focus_fill
    } else {
        Color32::from(
            egui::Rgba::from(palette.fill) * (1.0 - hover_factor)
                + egui::Rgba::from(palette.hover_fill) * hover_factor,
        )
    };

    // 6. Draw border
    let stroke = if is_open {
        palette.focus(options.invalid)
    } else {
        palette.border(hover_factor, options.invalid)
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
        palette.hint_text_color
    } else {
        palette.text_color
    };

    let display_text = if selected_text.is_empty() {
        options.placeholder
    } else {
        selected_text
    };

    // Layout text
    let font_id = style.font.font_id(ui.ctx());
    let text_width =
        (rect.width() - style.inner_margin.sum().x - style.arrow_icon_size - style.icon_spacing)
            .max(0.0);
    let mut job =
        egui::text::LayoutJob::simple(display_text.to_owned(), font_id, text_color, text_width);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = painter.layout_job(job);

    // Calculate text position (vertically centered, left aligned with padding)
    let text_pos = egui::pos2(
        rect.left() + f32::from(style.inner_margin.left),
        rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(text_pos, galley, text_color);

    // Draw Arrow Icon (aligned to right, with rotation animation when open)
    let arrow_color = style.arrow_icon_color;

    let arrow_size = style.arrow_icon_size;
    let arrow_center = egui::pos2(
        rect.right() - f32::from(style.inner_margin.right) - arrow_size / 2.0,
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

    if !enabled {
        response.on_hover_cursor(egui::CursorIcon::NotAllowed)
    } else {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// One option in a [`Select`]'s popup, marked with a check when `selected`. Inside a
/// select it takes the select's style.
///
/// ```ignore
/// if ui.add(SelectItem::new("Apple", fruit == "Apple")).clicked() { .. }
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct SelectItem {
    text: String,
    selected: bool,
    style: Option<SelectStyle>,
}

impl SelectItem {
    pub fn new(text: impl Into<String>, selected: bool) -> Self {
        Self {
            text: text.into(),
            selected,
            style: None,
        }
    }

    /// Defaults to the enclosing [`Select`]'s style, or [`SelectStyle::builder`]
    /// outside one.
    pub fn style(mut self, style: SelectStyle) -> Self {
        self.style = Some(style);
        self
    }
}

impl Widget for SelectItem {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self.style.clone().unwrap_or_else(|| {
            ui.data(|d| d.get_temp::<SelectStyle>(item_style_id()))
                .unwrap_or_else(|| SelectStyle::builder().build(ui))
        });
        draw_item(ui, &self.text, self.selected, &style)
    }
}

fn draw_item(ui: &mut Ui, text: &str, selected: bool, style: &SelectStyle) -> Response {
    let item_height = (style.min_height - 4.0).max(22.0);
    let size = egui::vec2(ui.available_width(), item_height);

    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::ListBoxOption, ui.is_enabled(), selected, text)
    });
    super::menu_nav::register(&response, selected);

    // A muted row under the pointer; the selected row is marked by its check.
    if response.hovered() || response.has_focus() {
        ui.painter().rect(
            rect,
            style.item_corner_radius,
            style.item_hover_fill,
            Stroke::NONE,
            egui::StrokeKind::Inside,
        );
    }

    let text_color = style.palette.text_color;
    let font_id = style.font.font_id(ui.ctx());
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font_id, text_color);
    let text_pos = egui::pos2(rect.left() + 8.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(text_pos, galley, text_color);

    if selected {
        let checkmark_center = egui::pos2(
            rect.right() - f32::from(style.inner_margin.right),
            rect.center().y,
        );
        let check_stroke = Stroke::new(1.5_f32, text_color);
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
        style.item_corner_radius,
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
            let style = SelectStyle::of(&theme, None, size);
            assert_eq!(style.min_height, button.min_height);
            assert_eq!(style.inner_margin, button.inner_margin);
            assert_eq!(style.font.size, button.text_size);
            assert_eq!(style.arrow_icon_size, button.icon_size);
            assert_eq!(style.icon_spacing, button.icon_spacing);
        }
    }
}
