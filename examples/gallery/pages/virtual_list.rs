use crate::i18n::Locale;
use eframe::egui;
use egui_component::{
    components::{scroll_area, text, virtual_list},
    theme::Theme,
};
pub fn show(ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
    scroll_area::render(
        ui,
        "virtual-list-example",
        scroll_area::ScrollAxes::Vertical,
        |ui| {
            // 10,000 rows, but only the ones near the view are drawn.
            virtual_list::render(
                ui,
                "rows",
                virtual_list::Options::default(),
                1..=10_000,
                |index| *index,
                |ui, index| {
                    text::render(
                        ui,
                        &locale.format("demo.virtualList:row", &[("index", &index.to_string())]),
                        text::Style::new(theme),
                        Default::default(),
                    );
                    // Rows may differ in height: each is measured as it is drawn.
                    if index % 4 == 0 {
                        text::render(
                            ui,
                            locale.text("demo.virtualList:detail"),
                            text::Style::new(theme).color(theme.colors.fg.subtle),
                            Default::default(),
                        );
                    }
                },
            );
        },
        scroll_area::Style::new_with_frame(theme)
            .min_height(240.0)
            .max_height(240.0)
            .auto_shrink([false, true]),
        Default::default(),
    );
}
