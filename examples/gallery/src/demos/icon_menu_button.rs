use super::Draw;
use eframe::egui;
use egui_component::{
    components::icon_menu_button::{IconMenuButton, IconWithTooltip},
    icon::lucide,
    toast::{Toast, ToastKind},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    // The first icon is the main action; the others are in the menu.
    let icons = [
        IconWithTooltip::new(lucide::TEXT_ALIGN_START, "Align left"),
        IconWithTooltip::new(lucide::TEXT_ALIGN_CENTER, "Align center"),
        IconWithTooltip::new(lucide::TEXT_ALIGN_END, "Align right"),
    ];
    let clicked = IconMenuButton::new(icons).id_salt("align").show(ui).inner;
    if let Some(index) = clicked {
        Toast::new(ToastKind::Info, format!("Picked icon {}", index + 1)).show(ui.ctx());
    }
}
