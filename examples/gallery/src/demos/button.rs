use super::Draw;
use eframe::egui;
use egui_component::{
    components::{
        Side,
        button::{Button, ButtonStyle},
    },
    icon::lucide,
    theme::{ButtonSize, ButtonVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[
    ("preview", preview),
    ("sizes", sizes),
    ("icons", icons),
    ("states", states),
    ("custom", custom),
];

pub fn preview(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        for (text, variant) in [
            ("Solid", ButtonVariant::Solid),
            ("Surface", ButtonVariant::Surface),
            ("Outline", ButtonVariant::Outline),
            ("Ghost", ButtonVariant::Ghost),
        ] {
            let style = ButtonStyle::from_theme(ui, variant, None, ButtonSize::Md);
            ui.add(Button::new(text).style(style));
        }
    });
}

pub fn sizes(ui: &mut egui::Ui) {
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 36.0), row, |ui| {
        for (text, size) in [
            ("Extra small", ButtonSize::Xs),
            ("Small", ButtonSize::Sm),
            ("Medium", ButtonSize::Md),
            ("Large", ButtonSize::Lg),
        ] {
            let style = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, size);
            ui.add(Button::new(text).style(style));
        }
    });
}

pub fn icons(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
        ui.add(Button::new("New branch").style(outline).icon_left(lucide::GIT_BRANCH));
        ui.add(Button::new("Continue").icon_right(lucide::ARROW_RIGHT));
    });
}

pub fn states(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
        ui.add_enabled(false, Button::new("Disabled").style(outline));
        ui.add(Button::new("Saving").loading(true));
        // The spinner can go at the end instead, in place of the icon there.
        let sending = Button::new("Sending")
            .style(outline)
            .icon_right(lucide::ARROW_RIGHT)
            .loading(true)
            .spinner_side(Side::End);
        ui.add(sending);
    });
}

pub fn custom(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        // A style from the theme, then the fields this button changes.
        let mut pill = ButtonStyle::from_theme(ui, ButtonVariant::Solid, None, ButtonSize::Md);
        pill.metrics.corner_radius = egui::CornerRadius::same(255);
        pill.metrics.padding_x = 20.0;
        ui.add(Button::new("Rounded").style(pill));
        // The same variant in another of the theme's color scales.
        let colors = egui_component::theme::current(ui).colors;
        let danger =
            ButtonStyle::from_theme(ui, ButtonVariant::Surface, Some(colors.red), ButtonSize::Md);
        ui.add(Button::new("Delete").style(danger));
        // A palette from a scale, set on any style.
        let done = ButtonStyle {
            palette: colors.green.to_button_palette(ButtonVariant::Outline),
            ..ButtonStyle::from_theme(ui, ButtonVariant::Ghost, None, ButtonSize::Md)
        };
        ui.add(Button::new("Done").style(done));
    });
}
