use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{
        field::{Field, FieldDirection, FieldStyle},
        switch::Switch,
        text_edit::{TextEdit, TextEditStyle},
    },
    theme::{TextEditSize, TextEditVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("horizontal", horizontal)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(320.0);
    let vertical = FieldStyle {
        direction: FieldDirection::Vertical,
        ..FieldStyle::from_theme(ui)
    };
    with_state(ui, String::new(), |ui, email: &mut String| {
        Field::new("Email").style(vertical).show(ui, |ui| {
            let style = TextEditStyle {
                width: Some(ui.available_width()),
                ..TextEditStyle::from_theme(ui, TextEditVariant::Outline, None, TextEditSize::Md)
            };
            ui.add(TextEdit::singleline(email).style(style).placeholder("you@example.com"))
        });
    });
}

pub fn horizontal(ui: &mut egui::Ui) {
    ui.set_width(360.0);
    // Clicking a label focuses its control, and toggles a switch.
    with_state(ui, true, |ui, on: &mut bool| {
        Field::new("Notifications").show(ui, |ui| ui.add(Switch::new(on)));
    });
    with_state(ui, String::from("Ada"), |ui, name: &mut String| {
        Field::new("Display name").show(ui, |ui| ui.add(TextEdit::singleline(name)));
    });
}
