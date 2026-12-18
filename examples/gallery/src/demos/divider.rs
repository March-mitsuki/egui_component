use super::Draw;
use eframe::egui;
use egui_component::components::{
    divider::Divider,
    text::{Text, TextStyle, TextVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(320.0);
    ui.label("Sign in with your email.");
    let theme = egui_component::theme::current(ui);
    let muted = TextStyle {
        size: theme.text_size.sm,
        color: theme.colors.gray.l6,
        ..TextStyle::from_theme(ui, TextVariant::Body)
    };
    Divider::new().show(ui, |ui| ui.add(Text::new("OR CONTINUE WITH").style(muted)));
    ui.label("Sign in with a passkey.");
}
