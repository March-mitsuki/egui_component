use crate::i18n::Locale;
use eframe::egui;
use egui_component::{
    components::{button, dialog, modal, text},
    theme::Theme,
};
pub fn show(ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
    let id = ui.make_persistent_id("dialog-open");
    let mut open = ui.data_mut(|data| data.get_temp::<bool>(id).unwrap_or(false));
    if button::render(
        ui,
        locale.text("demo.dialog:open"),
        button::Style::new_outline_md(theme),
        Default::default(),
    )
    .clicked()
    {
        open = true;
    }
    let response = dialog::render(
        ui.ctx(),
        id.with("dialog"),
        open,
        |slots| {
            slots.header(|ui| {
                modal::render_header(
                    ui,
                    theme,
                    locale.text("demo.dialog:heading"),
                    modal::HeaderOptions {
                        close_aria_label: locale.text("common:close"),
                    },
                );
            });
            slots.body(|ui| {
                text::render(
                    ui,
                    locale.text("demo.dialog:body"),
                    text::Style::new(theme),
                    Default::default(),
                );
            });
            slots.footer(|ui| {
                ui.add_space(8.0);
                if button::render(
                    ui,
                    locale.text("demo.dialog:confirm"),
                    button::Style::new_solid_md(theme),
                    Default::default(),
                )
                .clicked()
                {
                    ui.close();
                }
            });
        },
        dialog::Style::new(theme).size((280.0, 0.0)),
        Default::default(),
    );
    // Every close request (close button, Escape, backdrop, the button above) ends here.
    if response.should_close() {
        open = false;
    }
    ui.data_mut(|data| data.insert_temp(id, open));
}
