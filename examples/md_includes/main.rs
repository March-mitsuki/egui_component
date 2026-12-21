//! Code blocks whose code comes from files the compiler checks.
//!
//! A ```` ```rust file=PATH ```` block in `page.md` shows the file `include` returns
//! for `PATH`. The same files are modules of this example, and the page draws them
//! running under their code, through `<counter />` and `<greeting />` tags mapped to
//! the snippets' functions. So the code shown cannot drift from the code that runs.
//!
//! Strong text and headings use the font's Bold weight. egui's default fonts have one
//! weight, so the example loads Noto Sans CJK, a variable font with every weight; see
//! "Dynamic fonts" in the README.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
#[path = "snippets/counter.rs"]
mod counter;
#[path = "snippets/greeting.rs"]
mod greeting;
use std::cell::{Cell, RefCell};

use egui::Ui;
use egui_component::{
    components::scroll_area::ScrollArea,
    markdown::{self, Element},
    theme::UiTheme,
};

/// The text of each file a `file=` block may name. `include_str!` makes it part of
/// the binary, and the `mod`s above compile the same files.
fn include(path: &str) -> Option<&'static str> {
    match path {
        "snippets/counter.rs" => Some(include_str!("snippets/counter.rs")),
        "snippets/greeting.rs" => Some(include_str!("snippets/greeting.rs")),
        _ => None,
    }
}

fn parse() -> Result<markdown::Doc, markdown::Error> {
    let options = markdown::ParseOptions::default().include(&include);
    markdown::Doc::parse(include_str!("page.md"), options)
}

#[derive(Default)]
struct Demo {
    count: u32,
    name: String,
}

struct App {
    doc: markdown::Doc,
    demo: Demo,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("page")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    show(ui, &self.doc, &mut self.demo);
                });
        });
    }
}

fn show(ui: &mut Ui, doc: &markdown::Doc, demo: &mut Demo) {
    // The mapping is a `Fn`, so the state it changes goes in cells.
    let count = Cell::from_mut(&mut demo.count);
    let name = RefCell::new(&mut demo.name);
    markdown::Markdown::new("page", doc)
        .map(|ui, element, _| match element {
            Element::Html { source } if source.starts_with("<counter") => {
                let mut value = count.get();
                ui.horizontal(|ui| counter::counter(ui, &mut value));
                count.set(value);
                true
            }
            Element::Html { source } if source.starts_with("<greeting") => {
                ui.horizontal(|ui| greeting::greeting(ui, &mut name.borrow_mut()));
                true
            }
            _ => false,
        })
        .show(ui);
}

fn main() -> eframe::Result {
    let app = App {
        doc: parse().expect("page.md includes only files `include` knows"),
        demo: Demo::default(),
    };
    eframe::run_native(
        "Markdown: includes",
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
    fn the_page_shows_the_snippet_files() {
        let doc = parse().expect("every include resolves");
        let codes = RefCell::new(vec![]);
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
        ctx.run_ui(Default::default(), |ui| {
            markdown::Markdown::new("page", &doc)
                .map(|_, element, _| {
                    if let Element::CodeBlock { code, .. } = element {
                        codes.borrow_mut().push(code.to_string());
                    }
                    false
                })
                .show(ui);
        })
        .drop_without_applying_deltas();
        let trimmed = |s: &str| s.trim_end().to_owned();
        assert_eq!(
            codes.into_inner(),
            [
                trimmed(include_str!("snippets/counter.rs")),
                trimmed(include_str!("snippets/greeting.rs")),
            ]
        );
    }

    #[test]
    fn an_unknown_file_is_an_error_with_its_line() {
        let options = markdown::ParseOptions::default().include(&include);
        let error =
            markdown::Doc::parse("# Title\n\n```rust file=missing.rs\n```\n", options).unwrap_err();
        assert_eq!(error.line, 3);
    }

    #[test]
    fn the_snippets_run() {
        let doc = parse().unwrap();
        let mut demo = Demo::default();
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
        ctx.run_ui(Default::default(), |ui| show(ui, &doc, &mut demo))
            .drop_without_applying_deltas();
    }
}
