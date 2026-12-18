use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::select::{self, SelectSize},
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    let fruits = ["Apple", "Banana", "Blueberry", "Grapes", "Pineapple"];
    with_state(ui, None, |ui, picked: &mut Option<usize>| {
        let style = select::Style::new(theme, None, SelectSize::Md).width(Some(200.0));
        let id = ui.scope_id().with("fruit");
        let text = picked.map_or("", |i| fruits[i]);
        let options = select::Options::default().placeholder("Select a fruit");
        select::render(ui, id, text, style.clone(), options, |ui| {
            for (index, fruit) in fruits.into_iter().enumerate() {
                if select::render_item(ui, fruit, *picked == Some(index), &style, theme).clicked() {
                    *picked = Some(index);
                    egui::Popup::close_id(ui.ctx(), id);
                }
            }
        });
    });
}

pub fn sizes(ui: &mut egui::Ui, theme: &Theme) {
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 36.0), row, |ui| {
        for (size, label) in [
            (SelectSize::Xs, "Extra small"),
            (SelectSize::Sm, "Small"),
            (SelectSize::Md, "Medium"),
            (SelectSize::Lg, "Large"),
        ] {
            let style = select::Style::new(theme, None, size).width(Some(128.0));
            select::render(ui, ui.scope_id().with(label), label, style, Default::default(), |_| {});
        }
    });
}
