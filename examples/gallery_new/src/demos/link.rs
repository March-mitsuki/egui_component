use super::Draw;
use eframe::egui;
use egui_component::{
    components::{button, link, text},
    icon::lucide,
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("buttons", buttons)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    let new_tab = link::Options::default().open(Some(link::Target::NewTab));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        text::render(ui, "Built with", text::Style::new(theme), Default::default());
        link::render(ui, "egui", "https://github.com/emilk/egui", link::Style::new(theme), new_tab);
    });
    let style = link::Style::new_subtle(theme).icon_right(lucide::ARROW_RIGHT);
    link::render(ui, "Read the docs", "https://docs.rs/egui", style, new_tab);
}

pub fn buttons(ui: &mut egui::Ui, theme: &Theme) {
    // A link that looks like a button is still announced as a link.
    let new_tab = link::Options::default().open(Some(link::Target::NewTab));
    ui.horizontal(|ui| {
        let style = link::Style::button(button::Style::new_solid_md(theme));
        link::render(ui, "Get started", "https://docs.rs/egui_component", style, new_tab);
        let style = link::Style::button(button::Style::new_outline_md(theme));
        link::render(ui, "GitHub", "https://github.com/March-mitsuki/egui_component", style, new_tab);
    });
}
