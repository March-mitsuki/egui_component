use super::Draw;
use eframe::egui;
use egui_component::{
    components::{
        Side,
        badge::{self, Options},
        button::ButtonIcon,
    },
    icon::lucide,
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[
    ("preview", preview),
    ("icons", icons),
    ("loading", loading),
    ("colors", colors),
];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        badge::render(ui, "Badge", badge::Style::new_solid(theme), Default::default());
        badge::render(ui, "Secondary", badge::Style::new_surface(theme), Default::default());
        let destructive = badge::Style::new_surface_color(theme, theme.colors.red);
        badge::render(ui, "Destructive", destructive, Default::default());
        badge::render(ui, "Outline", badge::Style::new_outline(theme), Default::default());
    });
}

pub fn icons(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        let style = badge::Style::new_surface(theme).icon_left(ButtonIcon::Some(lucide::BADGE_CHECK));
        badge::render(ui, "Verified", style, Default::default());
        let style = badge::Style::new_outline(theme).icon_right(ButtonIcon::Some(lucide::BOOKMARK));
        badge::render(ui, "Bookmark", style, Default::default());
    });
}

pub fn loading(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        // The spinner takes the place of the icon on its side.
        let style = badge::Style::new_surface_color(theme, theme.colors.red);
        badge::render(ui, "Deleting", style, Options::default().loading(true));
        let options = Options::default().loading(true).spinner_side(Side::End);
        badge::render(ui, "Generating", badge::Style::new_surface(theme), options);
    });
}

pub fn colors(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        let blue = badge::Style::new_surface_color(theme, theme.colors.blue);
        badge::render(ui, "Blue", blue, Default::default());
        let green = badge::Style::new_surface_color(theme, theme.colors.green);
        badge::render(ui, "Green", green, Default::default());
        let red = badge::Style::new_surface_color(theme, theme.colors.red);
        badge::render(ui, "Red", red, Default::default());
    });
}
