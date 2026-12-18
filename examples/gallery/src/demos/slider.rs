use super::{Draw, with_state};
use eframe::egui;
use egui_component::{components::slider, theme::Theme};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("step", step)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(320.0);
    with_state(ui, 50.0, |ui, volume: &mut f32| {
        let options = slider::Options::default().aria_label("Volume");
        slider::render(ui, volume, 0.0..=100.0, slider::Style::new(theme), options);
    });
    let mut value = 30.0;
    let disabled = slider::Options::default().disabled(true);
    slider::render(ui, &mut value, 0.0..=100.0, slider::Style::new(theme), disabled);
}

pub fn step(ui: &mut egui::Ui, theme: &Theme) {
    with_state(ui, 2.0, |ui, rating: &mut f32| {
        ui.horizontal(|ui| {
            let options = slider::Options::default().step(1.0).aria_label("Rating");
            slider::render(ui, rating, 0.0..=5.0, slider::Style::new(theme).width(200.0), options);
            ui.label(format!("{rating:.0} / 5"));
        });
    });
}
