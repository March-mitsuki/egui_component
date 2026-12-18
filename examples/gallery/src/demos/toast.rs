use super::Draw;
use eframe::egui;
use egui_component::{
    components::button::{Button, ButtonStyle},
    theme::{ButtonSize, ButtonVariant},
    toast::{Toast, ToastKind},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
    ui.horizontal_wrapped(|ui| {
        for (label, kind, message) in [
            ("Info", ToastKind::Info, "Event has been created"),
            ("Success", ToastKind::Success, "Changes saved"),
            ("Warning", ToastKind::Warning, "Storage is almost full"),
            ("Error", ToastKind::Error, "Something went wrong"),
        ] {
            if ui.add(Button::new(label).style(outline)).clicked() {
                Toast::new(kind, message).show(ui.ctx());
            }
        }
    });
}
