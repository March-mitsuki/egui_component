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
use egui_component::{components::scroll_area, ecml, theme::UiTheme};
use state::State;

struct App {
    state: State,
    view: ecml::View<State>,
    theme: UiTheme,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        cjk_font::apply(ui.ctx());
        let theme = if ui.visuals().dark_mode {
            &self.theme.dark
        } else {
            &self.theme.light
        };
        egui::CentralPanel::default().show(ui, |ui| {
            scroll_area::render(
                ui,
                "page",
                scroll_area::ScrollAxes::Vertical,
                |ui| {
                    self.view.show(ui, theme, &mut self.state);
                },
                scroll_area::Style::new(theme).auto_shrink([false, false]),
                Default::default(),
            );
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
        theme: UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap(),
    };
    eframe::run_native(
        "Markdown with ECML — edit examples/md_ecml/page.md",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([620.0, 820.0]),
            ..Default::default()
        },
        Box::new(move |_| Ok(Box::new(app))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_loads_and_draws() {
        let mut view = view().unwrap_or_else(|e| panic!("{e}"));
        let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
        let mut state = State::default();
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            view.show(ui, &theme.light, &mut state)
        })
        .drop_without_applying_deltas();
        assert!(view.last_error().is_none(), "{:?}", view.last_error());
    }
}
