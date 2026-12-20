use egui::{Color32, CornerRadius, Stroke, Vec2};

use crate::{
    components::{checkbox, link, scroll_area, text},
    font::weight::FontWeight,
    theme::Theme,
};

use super::Alert;

/// The colors of GitHub alerts, one per [`Alert`] kind: the bar and the title.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AlertColors {
    pub note: Color32,
    pub tip: Color32,
    pub important: Color32,
    pub warning: Color32,
    pub caution: Color32,
}

impl AlertColors {
    pub fn get(&self, kind: Alert) -> Color32 {
        match kind {
            Alert::Note => self.note,
            Alert::Tip => self.tip,
            Alert::Important => self.important,
            Alert::Warning => self.warning,
            Alert::Caution => self.caution,
        }
    }
}

/// How a [`Markdown`](super::Markdown) document looks. Start from
/// [`MarkdownStyle::builder`].
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownStyle {
    /// Body text: paragraphs, list items, table cells.
    pub text: text::TextStyle,
    /// Sizes of `h1` to `h6`.
    pub heading_sizes: [f32; 6],
    pub heading_weight: FontWeight,
    pub heading_color: Color32,
    /// Space between blocks.
    pub block_spacing: f32,
    /// Space between the items of a list.
    pub item_spacing: f32,
    /// Links among the text: their colors and underline. Their size and font are the
    /// text's; `icon_right` and `button` are not used.
    pub link: link::LinkStyle,
    /// Inline code's text color and background.
    pub code_color: Color32,
    pub code_fill: Color32,
    /// The corners of inline code's background.
    pub code_corner_radius: CornerRadius,
    /// How far inline code's background reaches past its text: `x` on the left and
    /// right, which is also the room left beside it, `y` above and below.
    pub code_padding: Vec2,
    /// Code blocks.
    pub code_block_fill: Color32,
    pub code_block_inner_margin: egui::Margin,
    pub code_block_corner_radius: CornerRadius,
    pub code_size: f32,
    /// The bar on the left of a block quote.
    pub quote_bar_color: Color32,
    pub quote_bar_width: f32,
    pub quote_color: Color32,
    pub alert_colors: AlertColors,
    /// Width of a list's marker column, nested lists included.
    pub list_indent: f32,
    pub marker_color: Color32,
    /// The read-only checkbox of a task list item.
    pub checkbox: checkbox::CheckboxStyle,
    /// A table's outer border and the line under its header row.
    pub table_stroke: Stroke,
    /// The lines between a table's body rows.
    pub table_row_stroke: Stroke,
    /// The background of a table's header row.
    pub table_header_fill: Color32,
    /// The background of every second body row, the second, fourth and so on.
    pub table_stripe_fill: Color32,
    pub table_corner_radius: CornerRadius,
    /// Space around each cell's text: `x` on the left and right, `y` above and below.
    pub table_cell_padding: Vec2,
    /// The horizontal scroll areas of code blocks and tables that are wider than the
    /// document.
    pub scroll_area: scroll_area::ScrollAreaStyle,
    /// The source of raw HTML, drawn as text.
    pub html_color: Color32,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    MarkdownStyle => MarkdownStyleBuilder {
    }
    |theme, b| MarkdownStyle::of(theme)
}

impl MarkdownStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        let size = theme.text_size;
        let colors = &theme.colors;
        Self {
            text: text::TextStyle::of(theme, text::TextVariant::Body),
            heading_sizes: [
                size.xl * 1.6,
                size.xl * 1.25,
                size.xl,
                size.lg,
                size.md,
                size.sm,
            ],
            heading_weight: FontWeight::Bold,
            heading_color: colors.fg.base,
            block_spacing: 10.0,
            item_spacing: 4.0,
            link: link::LinkStyle::of(theme, link::LinkVariant::Text),
            code_color: colors.fg.base,
            code_fill: colors.bg.accent,
            code_corner_radius: CornerRadius::same(theme.corner_radius.sm as u8),
            code_padding: Vec2::new(4.0, 1.0),
            code_block_fill: colors.bg.subtle,
            code_block_inner_margin: egui::Margin::same(12),
            code_block_corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
            code_size: size.sm,
            quote_bar_color: colors.gray.l3,
            quote_bar_width: 3.0,
            quote_color: colors.fg.subtle,
            alert_colors: AlertColors {
                note: colors.blue.normal(),
                tip: colors.green.normal(),
                important: colors.primary.normal(),
                warning: colors.yellow.normal(),
                caution: colors.red.normal(),
            },
            list_indent: 24.0,
            marker_color: colors.fg.subtle,
            checkbox: checkbox::CheckboxStyle::of(theme, crate::theme::CheckboxSize::Sm, None),
            table_stroke: Stroke::new(1.0, colors.gray.l2),
            table_row_stroke: Stroke::new(1.0, colors.gray.l1),
            table_header_fill: colors.gray.l0,
            table_stripe_fill: colors.bg.subtle,
            table_corner_radius: CornerRadius::same(theme.corner_radius.md as u8),
            table_cell_padding: Vec2::new(12.0, 8.0),
            scroll_area: scroll_area::ScrollAreaStyle::default(),
            html_color: colors.fg.subtle,
        }
    }

    /// The size of an `h{level}` heading.
    pub fn heading_size(&self, level: u8) -> f32 {
        self.heading_sizes[(level.clamp(1, 6) - 1) as usize]
    }
}
