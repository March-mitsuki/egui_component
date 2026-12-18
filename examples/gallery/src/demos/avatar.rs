use super::Draw;
use eframe::egui;
use egui_component::{components::avatar, theme::Theme};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 40.0), row, |ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        // With no image, or until it loads, the avatar shows the name's initial.
        avatar::render(ui, "", "Ada Lovelace", avatar::Style::new_sm(theme), Default::default());
        avatar::render(ui, "", "Grace Hopper", avatar::Style::new_md(theme), Default::default());
        avatar::render(ui, "", "Katherine Johnson", avatar::Style::new_lg(theme), Default::default());
        let clickable = avatar::Options::default().sense(egui::Sense::click());
        let style = avatar::Style::new_lg(theme)
            .bg_color(theme.colors.primary.l1)
            .text_color(theme.colors.primary.l7);
        avatar::render(ui, "", "Margaret Hamilton", style, clickable);
    });
}
