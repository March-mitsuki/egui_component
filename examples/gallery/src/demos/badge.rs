use super::Draw;
use eframe::egui;
use egui_component::{
    components::{
        Side,
        badge::{Badge, BadgeStyle},
    },
    icon::lucide,
    theme::BadgeVariant,
};

pub const EXAMPLES: &[(&str, Draw)] = &[
    ("preview", preview),
    ("icons", icons),
    ("loading", loading),
    ("colors", colors),
];

pub fn preview(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add(Badge::new("Badge"));
        let surface = BadgeStyle::from_theme(ui, BadgeVariant::Surface, None);
        ui.add(Badge::new("Secondary").style(surface));
        let red = egui_component::theme::current(ui).colors.red;
        let destructive = BadgeStyle::from_theme(ui, BadgeVariant::Surface, Some(red));
        ui.add(Badge::new("Destructive").style(destructive));
        let outline = BadgeStyle::from_theme(ui, BadgeVariant::Outline, None);
        ui.add(Badge::new("Outline").style(outline));
    });
}

pub fn icons(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let surface = BadgeStyle::from_theme(ui, BadgeVariant::Surface, None);
        ui.add(Badge::new("Verified").style(surface).icon_left(lucide::BADGE_CHECK));
        let outline = BadgeStyle::from_theme(ui, BadgeVariant::Outline, None);
        ui.add(Badge::new("Bookmark").style(outline).icon_right(lucide::BOOKMARK));
    });
}

pub fn loading(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        // The spinner takes the place of the icon on its side.
        let red = egui_component::theme::current(ui).colors.red;
        let style = BadgeStyle::from_theme(ui, BadgeVariant::Surface, Some(red));
        ui.add(Badge::new("Deleting").style(style).loading(true));
        let surface = BadgeStyle::from_theme(ui, BadgeVariant::Surface, None);
        let generating = Badge::new("Generating").style(surface).loading(true);
        ui.add(generating.spinner_side(Side::End));
    });
}

pub fn colors(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let colors = egui_component::theme::current(ui).colors;
        for (name, color) in [("Blue", colors.blue), ("Green", colors.green), ("Red", colors.red)] {
            let style = BadgeStyle::from_theme(ui, BadgeVariant::Surface, Some(color));
            ui.add(Badge::new(name).style(style));
        }
    });
}
