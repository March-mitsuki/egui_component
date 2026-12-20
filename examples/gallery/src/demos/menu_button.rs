use super::Draw;
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        icon_button::{IconButton, IconButtonStyle},
        menu_button::MenuButton,
    },
    font::weight::FontWeight,
    icon::lucide,
    theme::{ButtonSize, ButtonVariant},
    toast::{Toast, ToastKind},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("icon", icon)];

pub fn preview(ui: &mut egui::Ui) {
    let outline = ButtonStyle::builder().variant(ButtonVariant::Outline).build(ui);
    let item = ButtonStyle {
        font_weight: FontWeight::Regular,
        ..ButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui)
    };
    let actions = ui.add(Button::new("Actions").style(outline).icon_right(lucide::CHEVRON_DOWN));
    MenuButton::new(&actions).show(|ui| {
        ui.set_width(180.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        for action in ["New file", "Duplicate", "Archive"] {
            let button = Button::new(action)
                .style(item)
                .width(ui.available_width())
                .content_align(egui::Align::Min);
            if ui.add(button).clicked() {
                Toast::new(ToastKind::Info, action).show(ui.ctx());
            }
        }
    });
}

pub fn icon(ui: &mut egui::Ui) {
    let outline = IconButtonStyle::builder().variant(ButtonVariant::Outline).build(ui);
    let item = ButtonStyle::builder().variant(ButtonVariant::Ghost).size(ButtonSize::Sm).build(ui);
    let more = ui.add(IconButton::new(lucide::ELLIPSIS, "More options").style(outline));
    MenuButton::new(&more).show(|ui| {
        ui.set_width(160.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        for (label, image) in [("Edit", lucide::PENCIL), ("Share", lucide::SHARE), ("Delete", lucide::TRASH)] {
            let button = Button::new(label)
                .style(item)
                .width(ui.available_width())
                .content_align(egui::Align::Min)
                .icon_left(image);
            ui.add(button);
        }
    });
}
