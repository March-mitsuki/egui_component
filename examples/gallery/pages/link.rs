use crate::i18n::Locale;
use eframe::egui;
use egui_component::{
    components::{button, link, text},
    icon::lucide,
    theme::Theme,
};
pub fn show(ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
    // A link among text. On the Web, NewTab keeps the gallery open.
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        text::render(
            ui,
            locale.text("demo.link:docs"),
            text::Style::new(theme),
            Default::default(),
        );
        link::render(
            ui,
            locale.text("demo.link:eguiDocs"),
            "https://docs.rs/egui",
            link::Style::new(theme),
            link::Options::default().open(Some(link::Target::NewTab)),
        );
    });

    // Leaving the app: an arrow after the text.
    link::render(
        ui,
        "GitHub",
        "https://github.com/March-mitsuki/egui_component",
        link::Style::new(theme).icon_right(lucide::EXTERNAL_LINK),
        link::Options::default().open(Some(link::Target::NewTab)),
    );

    // Quiet links that the app routes itself: open(None), then read clicked().
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 16.0;
        for (label, route) in [
            (locale.text("demo.link:home"), "/"),
            (locale.text("demo.link:pricing"), "/pricing"),
            (locale.text("demo.link:about"), "/about"),
        ] {
            let options = link::Options::default().open(None);
            if link::render(ui, label, route, link::Style::new_subtle(theme), options).clicked() {
                egui_component::toast::create(
                    ui.ctx(),
                    locale.format("demo.link:routed", &[("route", route)]),
                    egui_component::toast::ToastKind::Info,
                );
            }
        }
    });

    // Any button style, still a link for screen readers.
    ui.horizontal(|ui| {
        let options = link::Options::default().open(Some(link::Target::NewTab));
        for style in [
            button::Style::new_solid_md(theme),
            button::Style::new_outline_md(theme),
            button::Style::new_ghost_md(theme)
                .icon_right(button::ButtonIcon::Some(lucide::EXTERNAL_LINK)),
        ] {
            link::render(
                ui,
                locale.text("demo.link:changelog"),
                "https://github.com/March-mitsuki/egui_component/blob/main/CHANGELOG.md",
                link::Style::button(style),
                options,
            );
        }
    });
}
