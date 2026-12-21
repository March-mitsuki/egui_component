use egui_component::{
    components::button::{Button, ButtonStyle},
    theme::ButtonSize,
};

/// A button that counts its clicks.
pub fn counter(ui: &mut egui::Ui, count: &mut u32) {
    let style = ButtonStyle::builder().size(ButtonSize::Sm).build(ui);
    let button = Button::new(format!("Clicked {count} times")).style(style);
    if ui.add(button).clicked() {
        *count += 1;
    }
}
