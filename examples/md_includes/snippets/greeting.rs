use egui_component::{
    components::{text, text_edit},
    theme::Theme,
};

/// A name input and a greeting that follows it.
pub fn greeting(ui: &mut egui::Ui, theme: &Theme, name: &mut String) {
    let options = text_edit::Options::default().placeholder("Your name");
    text_edit::render(
        ui,
        name,
        text_edit::Style::new_outline_sm(theme).width(Some(200.0)),
        options,
    );
    let name = if name.is_empty() { "stranger" } else { name };
    text::render(
        ui,
        &format!("Hello, {name}!"),
        text::Style::new(theme),
        Default::default(),
    );
}
