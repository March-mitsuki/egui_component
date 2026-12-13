use super::{Draw, with_state};
use eframe::egui;
use egui_component::{components::checkbox, theme::Theme};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview), ("select_all", select_all)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    with_state(ui, true, |ui, accepted: &mut bool| {
        let style = checkbox::Style::new_md(theme);
        checkbox::render_with_label(ui, accepted, "Accept terms and conditions", style, Default::default());
    });
    with_state(ui, false, |ui, notify: &mut bool| {
        let style = checkbox::Style::new_md(theme);
        checkbox::render_with_label(ui, notify, "Email me about updates", style, Default::default());
    });
    let mut off = false;
    let disabled = checkbox::Options::default().disabled(true);
    checkbox::render_with_label(ui, &mut off, "Disabled", checkbox::Style::new_md(theme), disabled);
}

pub fn select_all(ui: &mut egui::Ui, theme: &Theme) {
    with_state(ui, [true, false, true], |ui, items: &mut [bool; 3]| {
        let checked = items.iter().filter(|c| **c).count();
        let mut all = checked == items.len();
        // A dash while only some are checked.
        let options = checkbox::Options::default().indeterminate(checked > 0 && !all);
        if checkbox::render_with_label(ui, &mut all, "All files", checkbox::Style::new_md(theme), options)
            .changed()
        {
            *items = [all; 3];
        }
        ui.indent("files", |ui| {
            for (item, name) in items.iter_mut().zip(["notes.md", "draft.pdf", "photo.png"]) {
                checkbox::render_with_label(ui, item, name, checkbox::Style::new_md(theme), Default::default());
            }
        });
    });
}
