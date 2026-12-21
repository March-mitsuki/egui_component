use egui_component::font::Font;
use super::Draw;
use eframe::egui;
use egui_component::{
    components::text::{Text, TextStyle, TextVariant},
    font::FontWeight,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("sizes", sizes)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(360.0);
    let theme = egui_component::theme::current(ui);
    let heading = TextStyle::builder().variant(TextVariant::Heading).build(ui);
    ui.add(Text::new("The quick brown fox").style(heading));
    ui.add(Text::new("Jumps over the lazy dog. Text wraps to the width it is given."));
    let muted = TextStyle {
        font: Font::new(theme.text_size.sm, FontWeight::Regular),
        color: theme.colors.gray.l6,
        ..TextStyle::builder().build(ui)
    };
    ui.add(Text::new("Last updated two days ago").style(muted));
}

pub fn sizes(ui: &mut egui::Ui) {
    let sizes = egui_component::theme::current(ui).text_size;
    for (size, font_weight) in [
        (sizes.xl, FontWeight::Bold),
        (sizes.lg, FontWeight::Medium),
        (sizes.md, FontWeight::Regular),
        (sizes.sm, FontWeight::Regular),
        (sizes.xs, FontWeight::Regular),
    ] {
        let style = TextStyle {
            font: Font::new(size, font_weight),
            ..TextStyle::builder().build(ui)
        };
        ui.add(Text::new(format!("{size}pt text")).style(style));
    }
}
