use egui_component::font::{Font, FontWeight};
use super::Draw;
use eframe::egui;
use egui_component::components::{
    scroll_area::{ScrollArea, ScrollAreaStyle},
    separator::Separator,
    text::{Text, TextStyle},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(220.0);
    let heading = TextStyle {
        font: Font::new(egui_component::theme::current(ui).text_size.md, FontWeight::Regular),
        ..TextStyle::builder().build(ui)
    };
    let framed = ScrollAreaStyle::builder().framed(true).build(ui);
    ScrollArea::vertical()
        .id_salt("tags")
        .style(framed)
        .max_height(240.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Text::new("Tags").style(heading));
            ui.add_space(8.0);
            for index in (1..=40).rev() {
                ui.label(format!("v1.2.0-beta.{index}"));
                ui.add(Separator::new());
            }
        });
}
