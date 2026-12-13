use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{field, switch},
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    with_state(ui, true, |ui, on: &mut bool| {
        field::render(
            ui,
            "Airplane mode",
            |ui| switch::render(ui, on, switch::Style::new(theme), Default::default()),
            field::Style::new(theme),
        );
    });
}

pub fn sizes(ui: &mut egui::Ui, theme: &Theme) {
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 22.0), row, |ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        for style in [
            switch::Style::new_sm(theme),
            switch::Style::new_md(theme),
            switch::Style::new_lg(theme),
            switch::Style::new_md_color(theme, theme.colors.green),
        ] {
            with_state(ui, true, |ui, on: &mut bool| {
                switch::render(ui, on, style, switch::Options::default().aria_label("Wi-Fi"));
            });
        }
        let mut off = false;
        let disabled = switch::Options::default().disabled(true).aria_label("Disabled");
        switch::render(ui, &mut off, switch::Style::new(theme), disabled);
    });
}
