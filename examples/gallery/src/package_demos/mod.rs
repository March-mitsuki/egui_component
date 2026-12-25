//! The live demos of packages that pages show with `<x-package of="dnd" />`: a canvas that
//! draws the demo, and under it the whole file that drew it, since a package is used with
//! state of its own around it. Each file has a `preview`, and works without the others.
mod dnd;
mod grid_layout;
mod message_scroll;
mod mix;

pub use mix::{Metric, plot};

use crate::{
    demo_source::shown,
    demos::{Draw, show_with_code},
    i18n::Locale,
};
use eframe::egui;
use egui_component::theme::Theme;

const DEMOS: &[(&str, Draw, &str)] = &[
    ("dnd", dnd::preview, include_str!("dnd.rs")),
    (
        "grid_layout",
        grid_layout::preview,
        include_str!("grid_layout.rs"),
    ),
    (
        "message_scroll",
        message_scroll::preview,
        include_str!("message_scroll.rs"),
    ),
    ("mix", mix::preview, include_str!("mix.rs")),
];

pub fn show(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    name: &str,
    id: egui::Id,
) -> egui::Response {
    match DEMOS.iter().find(|(n, ..)| *n == name) {
        Some((_, draw, file)) => show_with_code(ui, theme, locale, *draw, shown(file), id),
        None => ui.colored_label(theme.colors.red.l6, format!("No package demo `{name}`")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_demo_draws_in_both_modes() {
        for mode in [egui::Theme::Light, egui::Theme::Dark] {
            let ctx = egui::Context::default();
            egui_component::set_theme(&ctx, crate::theme());
            ctx.set_theme(mode);
            egui_extras::install_image_loaders(&ctx);
            for _ in 0..2 {
                ctx.run_ui(Default::default(), |ui| {
                    for (name, draw, _) in DEMOS {
                        ui.push_id(name, draw);
                    }
                })
                .drop_without_applying_deltas();
            }
        }
    }
}
