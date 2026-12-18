use super::Draw;
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        text::Text,
        tooltip::Tooltip,
    },
    theme::{ButtonSize, ButtonVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
    let response = ui.add(Button::new("Hover").style(outline));
    Tooltip::new(&response).show(|ui| ui.add(Text::new("Add to library")));
}
