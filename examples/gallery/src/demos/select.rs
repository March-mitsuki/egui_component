use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::select::{Select, SelectItem, SelectStyle},
    theme::SelectSize,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui) {
    let fruits = ["Apple", "Banana", "Blueberry", "Grapes", "Pineapple"];
    with_state(ui, None, |ui, picked: &mut Option<usize>| {
        let style = SelectStyle {
            width: Some(200.0),
            ..SelectStyle::from_theme(ui, None, SelectSize::Md)
        };
        let text = picked.map_or("", |i| fruits[i]);
        // Clicking an item closes the popup.
        Select::new("fruit", text)
            .style(style)
            .placeholder("Select a fruit")
            .show(ui, |ui| {
                for (index, fruit) in fruits.into_iter().enumerate() {
                    if ui.add(SelectItem::new(fruit, *picked == Some(index))).clicked() {
                        *picked = Some(index);
                    }
                }
            });
    });
}

pub fn sizes(ui: &mut egui::Ui) {
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 36.0), row, |ui| {
        for (size, label) in [
            (SelectSize::Xs, "Extra small"),
            (SelectSize::Sm, "Small"),
            (SelectSize::Md, "Medium"),
            (SelectSize::Lg, "Large"),
        ] {
            let style = SelectStyle {
                width: Some(128.0),
                ..SelectStyle::from_theme(ui, None, size)
            };
            Select::new(label, label).style(style).show(ui, |_| {});
        }
    });
}
