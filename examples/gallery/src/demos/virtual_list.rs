use super::Draw;
use eframe::egui;
use egui_component::{
    components::{scroll_area, virtual_list},
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(280.0);
    scroll_area::render(
        ui,
        "rows",
        scroll_area::ScrollAxes::Vertical,
        |ui| {
            ui.set_width(ui.available_width());
            // Only the rows in view are laid out.
            virtual_list::render(ui, "rows", virtual_list::Options::default(), 1..=10_000, |i| *i, |ui, i| {
                ui.label(format!("Row {i}"));
            });
        },
        scroll_area::Style::new_with_frame(theme).min_height(240.0).max_height(240.0),
        Default::default(),
    );
}
