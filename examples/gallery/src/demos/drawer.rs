use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        drawer::Drawer,
    },
    theme::{ButtonSize, ButtonVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
    with_state(ui, false, |ui, open: &mut bool| {
        if ui.add(Button::new("Open filters").style(outline)).clicked() {
            *open = true;
        }
        Drawer::new(ui.scope_id().with("drawer"))
            .open(open)
            .title("Filters")
            .footer(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(Button::new("Apply")).clicked() {
                        ui.close();
                    }
                    if ui.add(Button::new("Reset").style(outline)).clicked() {
                        ui.close();
                    }
                });
            })
            .show(ui.ctx(), |ui| {
                for index in 1..=30 {
                    ui.label(format!("Filter {index}"));
                }
            });
    });
}
