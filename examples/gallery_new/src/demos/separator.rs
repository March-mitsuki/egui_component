use super::Draw;
use eframe::egui;
use egui_component::{
    components::{separator, text},
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(280.0);
    let muted = text::Style::new(theme).color(theme.colors.gray.l6);
    text::render(ui, "egui_component", text::Style::new(theme), Default::default());
    text::render(ui, "Components for egui.", muted, Default::default());
    // Horizontal in a vertical layout, vertical in a horizontal one.
    separator::render(ui, 1.0);
    ui.horizontal(|ui| {
        ui.set_height(20.0);
        ui.label("Blog");
        separator::render(ui, 1.0);
        ui.label("Docs");
        separator::render(ui, 1.0);
        ui.label("Source");
    });
}
