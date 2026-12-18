use super::Draw;
use eframe::egui;
use egui_component::components::{
    separator::Separator,
    text::{Text, TextStyle, TextVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(280.0);
    let muted = TextStyle {
        color: egui_component::theme::current(ui).colors.gray.l6,
        ..TextStyle::from_theme(ui, TextVariant::Body)
    };
    ui.add(Text::new("egui_component"));
    ui.add(Text::new("Components for egui.").style(muted));
    // Horizontal in a vertical layout, vertical in a horizontal one.
    ui.add(Separator::new());
    ui.horizontal(|ui| {
        ui.set_height(20.0);
        ui.label("Blog");
        ui.add(Separator::new());
        ui.label("Docs");
        ui.add(Separator::new());
        ui.label("Source");
    });
}
