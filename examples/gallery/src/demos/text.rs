use super::Draw;
use eframe::egui;
use egui_component::{
    components::text,
    font::weight::FontWeight,
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(360.0);
    text::render(ui, "The quick brown fox", text::Style::new_heading(theme), Default::default());
    text::render(
        ui,
        "Jumps over the lazy dog. Text wraps to the width it is given.",
        text::Style::new(theme),
        Default::default(),
    );
    let muted = text::Style::new(theme).size(theme.text_size.sm).color(theme.colors.gray.l6);
    text::render(ui, "Last updated two days ago", muted, Default::default());
}

pub fn sizes(ui: &mut egui::Ui, theme: &Theme) {
    for (size, weight) in [
        (theme.text_size.xl, FontWeight::Bold),
        (theme.text_size.lg, FontWeight::Medium),
        (theme.text_size.md, FontWeight::Regular),
        (theme.text_size.sm, FontWeight::Regular),
        (theme.text_size.xs, FontWeight::Regular),
    ] {
        let style = text::Style::new(theme).size(size).font_weight(weight);
        text::render(ui, &format!("{size}pt text"), style, Default::default());
    }
}
