use super::{Draw, with_state};
use eframe::egui::{self, Color32};
use egui_component::components::{color_picker::ColorPicker, text::Text};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("alpha", alpha)];

pub fn preview(ui: &mut egui::Ui) {
    let primary = egui_component::theme::current(ui).colors.primary.l6;
    with_state(ui, primary, |ui, color: &mut Color32| {
        ui.horizontal(|ui| {
            ui.add(ColorPicker::new(color));
            ui.add(Text::new(color.to_hex()));
        });
    });
}

pub fn alpha(ui: &mut egui::Ui) {
    let initial = Color32::from_rgba_unmultiplied(107, 101, 245, 150);
    with_state(ui, initial, |ui, color: &mut Color32| {
        ui.add(ColorPicker::new(color).alpha(true));
    });
}
