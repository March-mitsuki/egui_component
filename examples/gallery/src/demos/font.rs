use egui_component::font::Font;
use super::Draw;
use eframe::egui;
use egui_component::{
    components::text::{Text, TextStyle},
    font::FontWeight,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    for weight in [
        FontWeight::Regular,
        FontWeight::Medium,
        FontWeight::SemiBold,
        FontWeight::Bold,
    ] {
        let style = TextStyle {
            font: Font::new(18.0, weight),
            ..TextStyle::builder().build(ui)
        };
        ui.add(Text::new(format!("{weight:?}: The quick brown fox")).style(style));
    }
}
