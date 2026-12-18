use super::Draw;
use eframe::egui;
use egui_component::{
    components::{button, text, tooltip},
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    let response = button::render(ui, "Hover", button::Style::new_outline_md(theme), Default::default());
    tooltip::render(
        &response,
        |ui| {
            text::render(ui, "Add to library", text::Style::new(theme), Default::default());
        },
        &tooltip::Style::new(theme),
        Default::default(),
    );
}
