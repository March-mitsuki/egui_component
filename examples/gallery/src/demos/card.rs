use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        card::{Card, CardStyle},
        field::{Field, FieldDirection, FieldStyle},
        text::{Text, TextStyle, TextVariant},
        text_edit::TextEdit,
    },
    font::weight::FontWeight,
    theme::{ButtonSize, ButtonVariant, CardSize},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui) {
    Card::new().show(ui, |ui| {
        ui.set_width(320.0);
        let theme = egui_component::theme::current(ui);
        let body = TextStyle::from_theme(ui, TextVariant::Body);
        let title = TextStyle {
            size: theme.text_size.lg,
            font_weight: FontWeight::Medium,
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
            ..FieldStyle::from_theme(ui)
        };
        with_state(ui, String::new(), |ui, name: &mut String| {
            Field::new("Name").style(vertical).show(ui, |ui| {
                ui.add(TextEdit::singleline(name).placeholder("My project"))
            });
        });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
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
            let style = CardStyle::from_theme(ui, size);
            Card::new().style(style).show(ui, |ui| ui.label(label));
        }
    });
}
