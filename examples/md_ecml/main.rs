//! A Markdown page with ECML in it, loaded with `Builder::load_markdown`.
//!
//! `ecml::source!` reads `page.md` from disk in native debug builds, and reloads it,
//! with the components it imports and the files it includes, when one is saved; the
//! Rust state is kept. Release and Web builds embed them all. Every heading is
//! drawn by `demos/heading.ecml`, mapped with `Builder::markdown_element`.
//!
//! Strong text and headings use the font's Bold weight. egui's default fonts have one
//! weight, so the example loads Noto Sans CJK, a variable font with every weight; see
//! "Dynamic fonts" in the README.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
/// The state, also shown on the page by a ```` file= ```` block.
#[path = "demos/state.rs"]
mod state;
use egui_component::{components::scroll_area::ScrollArea, ecml, theme::UiTheme};
use state::State;

struct App {
    state: State,
    view: ecml::View<State>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("page")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    self.view.show(ui, &mut self.state);
                });
        });
    }
}

fn view() -> Result<ecml::View<State>, ecml::Error> {
    ecml::View::<State>::builder()
        .bind("count", |s| s.count)
        .model("enabled", |s| s.enabled, |s, value| s.enabled = value)
        .on("increment", |s| s.count += 1)
        .on("reset", |s| s.count = 0)
        .markdown_element(
            egui_component::markdown::ElementKind::Heading,
            ecml::source!("examples/md_ecml/demos/heading.ecml"),
        )
        .load_markdown(ecml::source!("examples/md_ecml/page.md"))
}

fn main() -> eframe::Result {
    let app = App {
        state: State::default(),
        view: view().expect("page.md is valid"),
    };
    eframe::run_native(
        "Markdown with ECML — edit examples/md_ecml/page.md",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([620.0, 820.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            cjk_font::install(&cc.egui_ctx);
            egui_component::set_theme(
                &cc.egui_ctx,
                UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap(),
            );
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_loads_and_draws() {
        let mut view = view().unwrap_or_else(|e| panic!("{e}"));
        let mut state = State::default();
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
        ctx.run_ui(Default::default(), |ui| view.show(ui, &mut state))
            .drop_without_applying_deltas();
        assert!(view.last_error().is_none(), "{:?}", view.last_error());
    }
}
