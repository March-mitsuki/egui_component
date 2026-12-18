use super::Draw;
use eframe::egui;
use egui_component::{
    components::button,
    theme::Theme,
    toast,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal_wrapped(|ui| {
        for (label, kind, message) in [
            ("Info", toast::ToastKind::Info, "Event has been created"),
            ("Success", toast::ToastKind::Success, "Changes saved"),
            ("Warning", toast::ToastKind::Warning, "Storage is almost full"),
            ("Error", toast::ToastKind::Error, "Something went wrong"),
        ] {
            if button::render(ui, label, button::Style::new_outline_md(theme), Default::default()).clicked() {
                toast::create(ui.ctx(), message, kind);
            }
        }
    });
}
