use eframe::egui;
use egui_component::{
    components::button::{self, ButtonState},
    theme::Theme,
};

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.spacing_mut().item_spacing = egui::vec2(12.0, 16.0);
    ui.horizontal(|ui| {
        button::render(
            ui,
            "Solid",
            button::Style::new_solid_md(theme),
            Default::default(),
        );
        button::render(
            ui,
            "Surface",
            button::Style::new_surface_md(theme),
            Default::default(),
        );
        button::render(
            ui,
            "Outline",
            button::Style::new_outline_md(theme),
            Default::default(),
        );
        button::render(
            ui,
            "Ghost",
            button::Style::new_ghost_md(theme),
            Default::default(),
        );
    });
    ui.horizontal(|ui| {
        let disabled = button::Options::default().state(ButtonState::Disable);
        button::render(
            ui,
            "Disabled",
            button::Style::new_outline_md(theme),
            disabled,
        );
        let loading = button::Options::default().state(ButtonState::Loading);
        button::render(ui, "Loading", button::Style::new_solid_md(theme), loading);
        button::render(
            ui,
            "Small",
            button::Style::new_solid_sm(theme),
            Default::default(),
        );
        button::render(
            ui,
            "Large",
            button::Style::new_solid_lg(theme),
            Default::default(),
        );
    });
}
