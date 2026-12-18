use super::Draw;
use eframe::egui;
use egui_component::{components::icon, icon::lucide, theme::Theme};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        for image in [lucide::HOUSE, lucide::INBOX, lucide::CALENDAR, lucide::SEARCH, lucide::SETTINGS] {
            icon::render(ui, image, icon::Style::new(theme), Default::default());
        }
        // A named icon is announced by screen readers; the others are decorative.
        let style = icon::Style::new(theme).icon_size(20.0).box_size(20.0).color(theme.colors.red.l6);
        icon::render(ui, lucide::HEART, style, icon::Options::default().aria_label("Favorite"));
    });
}
