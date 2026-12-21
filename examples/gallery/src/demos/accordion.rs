use super::{Draw, with_state};
use eframe::egui;
use egui_component::components::{
    accordion::{Accordion, AccordionStyle},
    separator::Separator,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("independent", independent)];

pub fn preview(ui: &mut egui::Ui) {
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
            Accordion::new(title).open(&mut open).show(ui, |ui| {
                ui.label(body);
                // The body has no padding of its own, so leave room above the line.
                ui.add_space(8.0);
            });
            if open {
                *open_item = Some(index);
            } else if *open_item == Some(index) {
                *open_item = None;
            }
            ui.add(Separator::new());
        }
    });
}

pub fn independent(ui: &mut egui::Ui) {
    ui.set_width(360.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    // Without `open`, egui remembers each item's state by its ID.
    let style = AccordionStyle {
        show_body_guide: true,
        ..AccordionStyle::builder().build(ui)
    };
    Accordion::new("Shipping")
        .description("Times and costs")
        .default_open(true)
        .style(style)
        .show(ui, |ui| {
            ui.label("We ship to most countries within five working days.");
            ui.add_space(8.0);
        });
    ui.add(Separator::new());
    ui.add_enabled_ui(false, |ui| {
        Accordion::new("Returns").show(ui, |ui| {
            ui.label("Not available for this order.");
            ui.add_space(8.0);
        });
    });
}
