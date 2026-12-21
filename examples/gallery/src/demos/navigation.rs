use super::{Draw, with_state};
use eframe::egui;
use egui_component::components::navigation::{Navigation, NavigationItem};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(220.0);
    ui.spacing_mut().item_spacing.y = 2.0;
    with_state(ui, 0, |ui, current: &mut usize| {
        // The group is a navigation landmark for screen readers.
        Navigation::new("Settings").show(ui, |ui| {
            for (index, label) in ["Profile", "Account", "Notifications", "Billing"].into_iter().enumerate() {
                if ui.add(NavigationItem::new(label).current(*current == index)).clicked() {
                    *current = index;
                }
            }
        });
    });
}
