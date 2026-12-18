use egui_component::{
    components::{
        text::Text,
        text_edit::{TextEdit, TextEditStyle},
    },
    theme::{TextEditSize, TextEditVariant},
};

/// A name input and a greeting that follows it.
pub fn greeting(ui: &mut egui::Ui, name: &mut String) {
    let style = TextEditStyle {
        width: Some(200.0),
        ..TextEditStyle::from_theme(ui, TextEditVariant::Outline, None, TextEditSize::Sm)
    };
    ui.add(
        TextEdit::singleline(name)
            .style(style)
            .placeholder("Your name"),
    );
    let name = if name.is_empty() { "stranger" } else { name };
    ui.add(Text::new(format!("Hello, {name}!")));
}
