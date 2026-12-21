use super::Draw;
use eframe::egui;
use egui_component::components::{
    scroll_area::{ScrollArea, ScrollAreaStyle},
    virtual_list::VirtualList,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(280.0);
    ScrollArea::vertical()
        .id_salt("rows")
        .style(ScrollAreaStyle::builder().framed(true).build(ui))
        .min_height(240.0)
        .max_height(240.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // Only the rows in view are laid out.
            VirtualList::new("rows").show(ui, 1..=10_000, |i| *i, |ui, i| {
                ui.label(format!("Row {i}"));
            });
        });
}
