use super::Draw;
use eframe::egui;
use egui_component::{
    components::avatar::{Avatar, AvatarStyle},
    theme::AvatarSize,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    // One row as tall as the tallest item, so each is centered in it.
    let row = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 40.0), row, |ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        // With no image, or until it loads, the avatar shows the name's initial.
        let sm = AvatarStyle::builder().size(AvatarSize::Sm).build(ui);
        ui.add(Avatar::new("Ada Lovelace").style(sm));
        ui.add(Avatar::new("Grace Hopper"));
        let lg = AvatarStyle::builder().size(AvatarSize::Lg).build(ui);
        ui.add(Avatar::new("Katherine Johnson").style(lg.clone()));
        let primary = egui_component::theme::current(ui).colors.primary;
        let style = AvatarStyle {
            fill: primary.l1,
            text_color: primary.l7,
            ..lg
        };
        let clickable = Avatar::new("Margaret Hamilton").style(style).sense(egui::Sense::click());
        ui.add(clickable);
    });
}
