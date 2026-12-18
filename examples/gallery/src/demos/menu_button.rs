use super::Draw;
use eframe::egui;
use egui_component::{
    components::{button, icon_button, menu_button},
    icon::lucide,
    theme::Theme,
    toast,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("icon", icon)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    menu_button::render(
        ui,
        ui.scope_id().with("menu"),
        |ui| {
            let style = button::Style::new_outline_md(theme)
                .icon_right(button::ButtonIcon::Some(lucide::CHEVRON_DOWN));
            button::render(ui, "Actions", style, Default::default())
        },
        |ui| {
            ui.set_width(180.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            for action in ["New file", "Duplicate", "Archive"] {
                let style = button::Style::new_ghost_sm(theme)
                    .width(Some(ui.available_width()))
                    .content_align(egui::Align::Min)
                    .font_weight(egui_component::font::weight::FontWeight::Regular);
                if button::render(ui, action, style, Default::default()).clicked() {
                    toast::create(ui.ctx(), action, toast::ToastKind::Info);
                }
            }
        },
        menu_button::Style::new(theme),
        Default::default(),
    );
}

pub fn icon(ui: &mut egui::Ui, theme: &Theme) {
    menu_button::render(
        ui,
        ui.scope_id().with("more"),
        |ui| icon_button::render(ui, lucide::ELLIPSIS, "More options", icon_button::Style::new_outline_md(theme)),
        |ui| {
            ui.set_width(160.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            for (label, image) in [("Edit", lucide::PENCIL), ("Share", lucide::SHARE), ("Delete", lucide::TRASH)] {
                let style = button::Style::new_ghost_sm(theme)
                    .width(Some(ui.available_width()))
                    .content_align(egui::Align::Min)
                    .icon_left(button::ButtonIcon::Some(image));
                button::render(ui, label, style, Default::default());
            }
        },
        menu_button::Style::new(theme),
        Default::default(),
    );
}
