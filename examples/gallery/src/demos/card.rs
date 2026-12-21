use egui_component::font::Font;
use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        card::{Card, CardStyle},
        field::{Field, FieldDirection, FieldStyle},
        text::{Text, TextStyle},
        text_edit::TextEdit,
    },
    font::FontWeight,
    theme::{ButtonVariant, CardSize},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui) {
    Card::new().show(ui, |ui| {
        ui.set_width(320.0);
        let theme = egui_component::theme::current(ui);
        let body = TextStyle::builder().build(ui);
        let title = TextStyle {
            font: Font::new(theme.text_size.lg, FontWeight::Medium),
            ..body.clone()
        };
        ui.add(Text::new("Create a project").style(title));
        let muted = TextStyle {
            color: theme.colors.gray.l6,
            ..body
        };
        ui.add(Text::new("Deploy a new project in one click.").style(muted));
        ui.add_space(12.0);
        let vertical = FieldStyle {
            direction: FieldDirection::Vertical,
            ..FieldStyle::builder().build(ui)
        };
        with_state(ui, String::new(), |ui, name: &mut String| {
            Field::new("Name").style(vertical).show(ui, |ui| {
                ui.add(TextEdit::singleline(name).hint_text("My project"))
            });
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let outline = ButtonStyle::builder().variant(ButtonVariant::Outline).build(ui);
            ui.add(Button::new("Cancel").style(outline));
            ui.add(Button::new("Deploy"));
        });
    });
}

pub fn sizes(ui: &mut egui::Ui) {
    ui.horizontal_top(|ui| {
        for (label, size) in [
            ("Small", CardSize::Sm),
            ("Medium", CardSize::Md),
            ("Large", CardSize::Lg),
        ] {
            let style = CardStyle::builder().size(size).build(ui);
            Card::new().style(style).show(ui, |ui| ui.label(label));
        }
    });
}
