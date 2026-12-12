//! The smallest Markdown page: parse a document once, then draw it every frame inside a
//! scroll area, with every element drawn the default way.
//!
//! Strong text and headings use the font's Bold weight. egui's default fonts have one
//! weight, so the example loads Noto Sans CJK, a variable font with every weight; see
//! "Dynamic fonts" in the README.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
use egui_component::{components::scroll_area, markdown, theme::UiTheme};

struct App {
    /// Parsed once: parse again only when the source changes.
    doc: markdown::Doc,
    theme: UiTheme,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        show(ui, &self.theme, &self.doc);
    }
}

fn show(ui: &mut egui::Ui, theme: &UiTheme, doc: &markdown::Doc) {
    cjk_font::apply(ui.ctx());
    let theme = if ui.visuals().dark_mode {
        &theme.dark
    } else {
        &theme.light
    };
    egui::CentralPanel::default().show(ui, |ui| {
        scroll_area::render(
            ui,
            "page",
            scroll_area::ScrollAxes::Vertical,
            |ui| {
                markdown::render(
                    ui,
                    "hello",
                    doc,
                    markdown::Style::new(theme),
                    markdown::Options::default(),
                    // Draw every element the default way; see md_component_mapping.
                    |_, _, _| false,
                );
            },
            scroll_area::Style::new(theme).auto_shrink([false, false]),
            Default::default(),
        );
    });
}

fn parse() -> markdown::Doc {
    markdown::Doc::parse(include_str!("hello.md"), Default::default())
        .expect("hello.md is valid Markdown")
}

fn main() -> eframe::Result {
    let app = App {
        doc: parse(),
        theme: UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap(),
    };
    eframe::run_native(
        "Markdown: hello world",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 720.0]),
            ..Default::default()
        },
        Box::new(move |_| Ok(Box::new(app))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_parses_and_draws() {
        let doc = parse();
        let titles: Vec<_> = doc.headings().iter().map(|h| h.slug.as_str()).collect();
        assert_eq!(titles, ["hello-markdown", "what-it-understands"]);
        let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| show(ui, &theme, &doc))
            .drop_without_applying_deltas();
    }
}
