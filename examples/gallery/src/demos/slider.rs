use super::{Draw, with_state};
use eframe::egui;
use egui_component::components::slider::{Slider, SliderStyle};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("step", step)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(320.0);
    with_state(ui, 50.0, |ui, volume: &mut f32| {
        ui.add(Slider::new(volume, 0.0..=100.0).aria_label("Volume"));
    });
    let mut value = 30.0;
    ui.add_enabled(false, Slider::new(&mut value, 0.0..=100.0));
}

pub fn step(ui: &mut egui::Ui) {
    with_state(ui, 2.0, |ui, rating: &mut f32| {
        ui.horizontal(|ui| {
            let style = SliderStyle {
                width: 200.0,
                ..SliderStyle::builder().build(ui)
            };
            let slider = Slider::new(rating, 0.0..=5.0).style(style).step(1.0).aria_label("Rating");
            ui.add(slider);
            ui.label(format!("{rating:.0} / 5"));
        });
    });
}
