use egui_component::{components::button, theme::Theme};

/// A button that counts its clicks.
pub fn counter(ui: &mut egui::Ui, theme: &Theme, count: &mut u32) {
    let label = format!("Clicked {count} times");
    if button::render(
        ui,
        &label,
        button::Style::new_solid_sm(theme),
        Default::default(),
    )
    .clicked()
    {
        *count += 1;
    }
}
