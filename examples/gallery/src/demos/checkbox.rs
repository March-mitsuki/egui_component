use super::{Draw, with_state};
use eframe::egui;
use egui_component::components::checkbox::Checkbox;

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("select_all", select_all)];

pub fn preview(ui: &mut egui::Ui) {
    with_state(ui, true, |ui, accepted: &mut bool| {
        ui.add(Checkbox::new(accepted, "Accept terms and conditions"));
    });
    with_state(ui, false, |ui, notify: &mut bool| {
        ui.add(Checkbox::new(notify, "Email me about updates"));
    });
    let mut off = false;
    ui.add_enabled(false, Checkbox::new(&mut off, "Disabled"));
}

pub fn select_all(ui: &mut egui::Ui) {
    with_state(ui, [true, false, true], |ui, items: &mut [bool; 3]| {
        let checked = items.iter().filter(|c| **c).count();
        let mut all = checked == items.len();
        // A dash while only some are checked.
        let some = checked > 0 && !all;
        let parent = Checkbox::new(&mut all, "All files").indeterminate(some);
        if ui.add(parent).changed() {
            *items = [all; 3];
        }
        ui.indent("files", |ui| {
            for (item, name) in items.iter_mut().zip(["notes.md", "draft.pdf", "photo.png"]) {
                ui.add(Checkbox::new(item, name));
            }
        });
    });
}
