use super::Draw;
use eframe::egui;
use egui_component::components::progress::Progress;

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("indeterminate", indeterminate)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(320.0);
    ui.spacing_mut().item_spacing.y = 16.0;
    for value in [0.25, 0.6, 1.0] {
        ui.add(Progress::new(Some(value)));
    }
}

pub fn indeterminate(ui: &mut egui::Ui) {
    ui.set_width(320.0);
    // `None` when the total is unknown.
    ui.add(Progress::new(None).aria_label("Loading"));
}
