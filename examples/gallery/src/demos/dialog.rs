use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        dialog::Dialog,
        text::{Text, TextStyle, TextVariant},
    },
    theme::{ButtonSize, ButtonVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
    let muted = TextStyle {
        color: egui_component::theme::current(ui).colors.gray.l6,
        ..TextStyle::from_theme(ui, TextVariant::Body)
    };
    with_state(ui, false, |ui, open: &mut bool| {
        if ui.add(Button::new("Edit profile").style(outline)).clicked() {
            *open = true;
        }
        Dialog::new(ui.scope_id().with("dialog"))
            .open(open)
            .title("Edit profile")
            .footer(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // `ui.close()` asks the dialog to close, like the close button.
                    if ui.add(Button::new("Save")).clicked() {
                        ui.close();
                    }
                    if ui.add(Button::new("Cancel").style(outline)).clicked() {
                        ui.close();
                    }
                });
            })
            .show(ui.ctx(), |ui| {
                let body = "Make changes to your profile here. Save when you're done.";
                ui.add(Text::new(body).style(muted));
            });
    });
}
