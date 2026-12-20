use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{
        field::Field,
        switch::{Switch, SwitchStyle},
    },
    theme::SwitchSize,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui) {
    with_state(ui, true, |ui, on: &mut bool| {
        Field::new("Airplane mode").show(ui, |ui| ui.add(Switch::new(on)));
    });
}

pub fn sizes(ui: &mut egui::Ui) {
    let green = egui_component::theme::current(ui).colors.green;
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 22.0), row, |ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        for (size, color) in [
            (SwitchSize::Sm, None),
            (SwitchSize::Md, None),
            (SwitchSize::Lg, None),
            (SwitchSize::Md, Some(green)),
        ] {
            let style = SwitchStyle::builder().size(size).color(color).build(ui);
            with_state(ui, true, |ui, on: &mut bool| {
                ui.add(Switch::new(on).style(style).aria_label("Wi-Fi"));
            });
        }
        let mut off = false;
        ui.add_enabled(false, Switch::new(&mut off).aria_label("Disabled"));
    });
}
