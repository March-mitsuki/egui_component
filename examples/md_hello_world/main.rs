//! The smallest Markdown page: parse a document once, then draw it every frame inside a
//! scroll area, with every element drawn the default way.
//!
//! Strong text and headings use the font's Bold weight. egui's default fonts have one
//! weight, so the example loads Noto Sans CJK, a variable font with every weight; see
//! "Dynamic fonts" in the README.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
use egui_component::{components::scroll_area::ScrollArea, markdown};

struct App {
    /// Parsed once: parse again only when the source changes.
    doc: markdown::Doc,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        show(ui, &self.doc);
    }
}

/// Drawn in the default theme; `egui_component::set_theme` sets another.
fn show(ui: &mut egui::Ui, doc: &markdown::Doc) {
    egui::CentralPanel::default().show(ui, |ui| {
        ScrollArea::vertical()
            .id_salt("page")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Every element drawn the default way; see md_component_mapping.
                markdown::Markdown::new("hello", doc).show(ui);
            });
    });
}

fn parse() -> markdown::Doc {
    markdown::Doc::parse(include_str!("hello.md"), Default::default())
        .expect("hello.md is valid Markdown")
}

fn main() -> eframe::Result {
    let app = App { doc: parse() };
    eframe::run_native(
        "Markdown: hello world",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([520.0, 720.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            cjk_font::install(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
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
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| show(ui, &doc))
            .drop_without_applying_deltas();
    }
}
