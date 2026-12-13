use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{field, text_edit},
    theme::Theme,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("states", states)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(280.0);
    with_state(ui, String::new(), |ui, email: &mut String| {
        let options = text_edit::Options::default().placeholder("Email");
        text_edit::render(ui, email, text_edit::Style::new_outline_md(theme), options);
    });
}

pub fn states(ui: &mut egui::Ui, theme: &Theme) {
    ui.set_width(280.0);
    ui.spacing_mut().item_spacing.y = 12.0;
    with_state(ui, String::from("hunter2"), |ui, password: &mut String| {
        field::render(
            ui,
            "Password",
            |ui| {
                let options = text_edit::Options::default().input_type(text_edit::InputType::Password);
                text_edit::render(ui, password, text_edit::Style::new_outline_md(theme), options)
            },
            field::Style::new(theme).direction(field::FieldDirection::Vertical),
        );
    });
    with_state(ui, String::from("not-an-email"), |ui, email: &mut String| {
        let options = text_edit::Options::default().is_invalid(true);
        text_edit::render(ui, email, text_edit::Style::new_outline_md(theme), options);
    });
    let mut locked = String::from("Read only");
    let options = text_edit::Options::default().disabled(true);
    text_edit::render(ui, &mut locked, text_edit::Style::new_outline_md(theme), options);
}
