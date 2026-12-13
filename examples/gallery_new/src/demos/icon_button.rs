use super::Draw;
use eframe::egui;
use egui_component::{
    components::{icon_button, text, tooltip},
    icon::lucide,
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        icon_button::render(ui, lucide::PLUS, "Add", icon_button::Style::new_solid_md(theme));
        icon_button::render(ui, lucide::PENCIL, "Edit", icon_button::Style::new_surface_md(theme));
        icon_button::render(ui, lucide::SHARE, "Share", icon_button::Style::new_outline_md(theme));
        let response = icon_button::render(ui, lucide::TRASH, "Delete", icon_button::Style::new_ghost_md(theme));
        // The aria label is not drawn, so a tooltip names the action for sighted users.
        tooltip::render(
            &response,
            |ui| {
                text::render(ui, "Delete", text::Style::new(theme), Default::default());
            },
            &tooltip::Style::new(theme),
            Default::default(),
        );
    });
}

pub fn sizes(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal(|ui| {
        for style in [
            icon_button::Style::new_outline_xs(theme),
            icon_button::Style::new_outline_sm(theme),
            icon_button::Style::new_outline_md(theme),
            icon_button::Style::new_outline_lg(theme),
        ] {
            icon_button::render(ui, lucide::SETTINGS, "Settings", style);
        }
    });
}
