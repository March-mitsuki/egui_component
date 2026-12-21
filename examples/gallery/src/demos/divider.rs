use egui_component::font::{Font, FontWeight};
use super::Draw;
use eframe::egui;
use egui_component::components::{
    divider::Divider,
    text::{Text, TextStyle},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(320.0);
    ui.label("Sign in with your email.");
    let theme = egui_component::theme::current(ui);
    let muted = TextStyle {
        font: Font::new(theme.text_size.sm, FontWeight::Regular),
        color: theme.colors.gray.l6,
        ..TextStyle::builder().build(ui)
    };
    Divider::new().show(ui, |ui| ui.add(Text::new("OR CONTINUE WITH").style(muted)));
    ui.label("Sign in with a passkey.");
}
