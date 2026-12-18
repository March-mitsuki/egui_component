use super::Draw;
use eframe::egui;
use egui_component::{
    components::{scroll_area, separator, text},
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(220.0);
    scroll_area::render(
        ui,
        "tags",
        scroll_area::ScrollAxes::Vertical,
        |ui| {
            ui.set_width(ui.available_width());
            text::render(ui, "Tags", text::Style::new(theme).size(theme.text_size.md), Default::default());
            ui.add_space(8.0);
            for index in (1..=40).rev() {
                ui.label(format!("v1.2.0-beta.{index}"));
                separator::render(ui, 1.0);
            }
        },
        scroll_area::Style::new_with_frame(theme).max_height(240.0),
        Default::default(),
    );
}
