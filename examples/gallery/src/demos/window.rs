use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        window::Window,
    },
    theme::{ButtonSize, ButtonVariant},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    let outline = ButtonStyle::from_theme(ui, ButtonVariant::Outline, None, ButtonSize::Md);
    with_state(ui, false, |ui, open: &mut bool| {
        if ui.add(Button::new("Open window").style(outline)).clicked() {
            *open = true;
        }
        let pos = ui.min_rect().left_top() + egui::vec2(0.0, 48.0);
        Window::new("Inspector")
            .id(ui.scope_id().with("window"))
            .open(open)
            .default_pos(pos)
            .show(ui.ctx(), |ui| {
                // The body has no padding of its own, so give it some.
                egui::Frame::NONE
                    .inner_margin(egui::Margin {
                        left: 12,
                        right: 12,
                        top: 4,
                        bottom: 12,
                    })
                    .show(ui, |ui| {
                        ui.label("Drag the header to move the window.");
                    });
            });
    });
}
