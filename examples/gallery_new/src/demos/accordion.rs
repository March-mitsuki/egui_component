use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{accordion, separator},
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("independent", independent)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(360.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    let items = [
        ("Is it accessible?", "Yes. The header is a button and Enter or Space toggles it."),
        ("Is it styled?", "It comes with quiet defaults that match the other components."),
        ("Is it animated?", "Yes. It opens and closes smoothly."),
    ];
    // One item open at a time: the caller owns which one.
    with_state(ui, Some(0), |ui, open_item: &mut Option<usize>| {
        for (index, (title, body)) in items.into_iter().enumerate() {
            let mut open = *open_item == Some(index);
            accordion::render(
                ui,
                ui.scope_id().with(index),
                title,
                Some(&mut open),
                |ui| {
                    ui.label(body);
                    // The body has no padding of its own, so leave room above the line.
                    ui.add_space(8.0);
                },
                accordion::Style::new(theme),
                Default::default(),
            );
            if open {
                *open_item = Some(index);
            } else if *open_item == Some(index) {
                *open_item = None;
            }
            separator::render(ui, 1.0);
        }
    });
}

pub fn independent(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(360.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    // Without `open`, egui remembers each item's state by its ID.
    accordion::render(
        ui,
        ui.scope_id().with("shipping"),
        "Shipping",
        None,
        |ui| {
            ui.label("We ship to most countries within five working days.");
            ui.add_space(8.0);
        },
        accordion::Style::new(theme).show_body_guide(true),
        accordion::Options::default()
            .default_open(true)
            .description("Times and costs"),
    );
    separator::render(ui, 1.0);
    accordion::render(
        ui,
        ui.scope_id().with("returns"),
        "Returns",
        None,
        |ui| {
            ui.label("Not available for this order.");
            ui.add_space(8.0);
        },
        accordion::Style::new(theme),
        accordion::Options::default().disabled(true),
    );
}
