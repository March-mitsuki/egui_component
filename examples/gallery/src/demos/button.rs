use super::Draw;
use eframe::egui;
use egui_component::{
    components::{
        Side,
        button::{self, ButtonIcon, ButtonState},
    },
    icon::lucide,
    theme::{ButtonVariant, Theme},
};

pub const EXAMPLES: &[(&str, Draw)] = &[
    ("preview", preview),
    ("sizes", sizes),
    ("icons", icons),
    ("states", states),
    ("custom", custom),
];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        button::render(ui, "Solid", button::Style::new_solid_md(theme), Default::default());
        button::render(ui, "Surface", button::Style::new_surface_md(theme), Default::default());
        button::render(ui, "Outline", button::Style::new_outline_md(theme), Default::default());
        button::render(ui, "Ghost", button::Style::new_ghost_md(theme), Default::default());
    });
}

pub fn sizes(ui: &mut egui::Ui, theme: &Theme) {
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 36.0), row, |ui| {
        button::render(ui, "Extra small", button::Style::new_outline_xs(theme), Default::default());
        button::render(ui, "Small", button::Style::new_outline_sm(theme), Default::default());
        button::render(ui, "Medium", button::Style::new_outline_md(theme), Default::default());
        button::render(ui, "Large", button::Style::new_outline_lg(theme), Default::default());
    });
}

pub fn icons(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        let style = button::Style::new_outline_md(theme).icon_left(ButtonIcon::Some(lucide::GIT_BRANCH));
        button::render(ui, "New branch", style, Default::default());
        let style = button::Style::new_solid_md(theme).icon_right(ButtonIcon::Some(lucide::ARROW_RIGHT));
        button::render(ui, "Continue", style, Default::default());
    });
}

pub fn states(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        let disabled = button::Options::default().state(ButtonState::Disable);
        button::render(ui, "Disabled", button::Style::new_outline_md(theme), disabled);
        let loading = button::Options::default().state(ButtonState::Loading);
        button::render(ui, "Saving", button::Style::new_solid_md(theme), loading);
        // The spinner can go at the end instead, in place of the icon there.
        let style = button::Style::new_outline_md(theme).icon_right(ButtonIcon::Some(lucide::ARROW_RIGHT));
        button::render(ui, "Sending", style, loading.spinner_side(Side::End));
    });
}

pub fn custom(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        // A preset, then the fields this button changes.
        let pill = button::Style::new_solid_md(theme)
            .corner_radius(egui::CornerRadius::same(255))
            .padding_x(20.0);
        button::render(ui, "Rounded", pill, Default::default());
        // The same variant in another of the theme's color scales.
        let danger = button::Style::new_surface_md_color(theme, theme.colors.red);
        button::render(ui, "Delete", danger, Default::default());
        // A palette from a scale, set on any preset.
        let palette = theme.colors.green.to_button_palette(ButtonVariant::Outline);
        let done = button::Style::new_ghost_md(theme).palette(palette);
        button::render(ui, "Done", done, Default::default());
    });
}
