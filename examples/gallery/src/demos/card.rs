use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{button, card, field, text, text_edit},
    font::weight::FontWeight,
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    card::render(
        ui,
        |ui| {
            ui.set_width(320.0);
            let title = text::Style::new(theme)
                .size(theme.text_size.lg)
                .font_weight(FontWeight::Medium);
            text::render(ui, "Create a project", title, Default::default());
            let muted = text::Style::new(theme).color(theme.colors.gray.l6);
            text::render(ui, "Deploy a new project in one click.", muted, Default::default());
            ui.add_space(12.0);
            let vertical = field::Style::new(theme).direction(field::FieldDirection::Vertical);
            with_state(ui, String::new(), |ui, name: &mut String| {
                field::render(
                    ui,
                    "Name",
                    |ui| {
                        let style = text_edit::Style::new_outline_md(theme).width(Some(ui.available_width()));
                        let options = text_edit::Options::default().placeholder("My project");
                        text_edit::render(ui, name, style, options)
                    },
                    vertical,
                );
            });
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                button::render(ui, "Cancel", button::Style::new_outline_md(theme), Default::default());
                button::render(ui, "Deploy", button::Style::new_solid_md(theme), Default::default());
            });
        },
        card::Style::new_md(theme),
    );
}

pub fn sizes(ui: &mut egui::Ui, theme: &Theme) {
    ui.horizontal_top(|ui| {
        for (label, style) in [
            ("Small", card::Style::new_sm(theme)),
            ("Medium", card::Style::new_md(theme)),
            ("Large", card::Style::new_lg(theme)),
        ] {
            card::render(ui, |ui| ui.label(label), style);
        }
    });
}
