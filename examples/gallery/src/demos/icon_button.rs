use super::Draw;
use eframe::egui;
use egui_component::{
    components::{
        icon_button::{IconButton, IconButtonStyle},
        text::Text,
        tooltip::Tooltip,
    },
    icon::lucide,
    theme::{ButtonSize, ButtonVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let style = |ui: &egui::Ui, variant| IconButtonStyle::builder().variant(variant).build(ui);
        ui.add(IconButton::new(lucide::PLUS, "Add"));
        ui.add(IconButton::new(lucide::PENCIL, "Edit").style(style(ui, ButtonVariant::Surface)));
        ui.add(IconButton::new(lucide::SHARE, "Share").style(style(ui, ButtonVariant::Outline)));
        let delete = IconButton::new(lucide::TRASH, "Delete").style(style(ui, ButtonVariant::Ghost));
        let response = ui.add(delete);
        // The aria label is not drawn, so a tooltip names the action for sighted users.
        Tooltip::new(&response).show(|ui| ui.add(Text::new("Delete")));
    });
}

pub fn sizes(ui: &mut egui::Ui) {
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 36.0), row, |ui| {
        for size in [ButtonSize::Xs, ButtonSize::Sm, ButtonSize::Md, ButtonSize::Lg] {
            let style = IconButtonStyle::builder().variant(ButtonVariant::Outline).size(size).build(ui);
            ui.add(IconButton::new(lucide::SETTINGS, "Settings").style(style));
        }
    });
}
