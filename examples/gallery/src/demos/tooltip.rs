use super::Draw;
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        text::Text,
        tooltip::Tooltip,
    },
    theme::ButtonVariant,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    let outline = ButtonStyle::builder().variant(ButtonVariant::Outline).build(ui);
    let response = ui.add(Button::new("Hover").style(outline));
    Tooltip::new(&response).show(|ui| ui.add(Text::new("Add to library")));
}
