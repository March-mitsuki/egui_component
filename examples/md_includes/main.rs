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
    components::scroll_area,
    markdown::{self, Element},
    theme::{Theme, UiTheme},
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
    theme: UiTheme,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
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
                    show(ui, theme, &self.doc, &mut self.demo);
                },
                scroll_area::Style::new(theme).auto_shrink([false, false]),
                Default::default(),
            );
        });
    }
}

fn show(ui: &mut Ui, theme: &Theme, doc: &markdown::Doc, demo: &mut Demo) {
    cjk_font::apply(ui.ctx());
    // The mapping is a `Fn`, so the state it changes goes in cells.
    let count = Cell::from_mut(&mut demo.count);
    let name = RefCell::new(&mut demo.name);
    markdown::render(
        ui,
        "page",
        doc,
        markdown::Style::new(theme),
        Default::default(),
        |ui, element, _| match element {
            Element::Html { source } if source.starts_with("<counter") => {
                let mut value = count.get();
                ui.horizontal(|ui| counter::counter(ui, theme, &mut value));
                count.set(value);
                true
            }
            Element::Html { source } if source.starts_with("<greeting") => {
                ui.horizontal(|ui| greeting::greeting(ui, theme, &mut name.borrow_mut()));
                true
            }
            _ => false,
        },
    );
}

fn main() -> eframe::Result {
    let app = App {
        doc: parse().expect("page.md includes only files `include` knows"),
        demo: Demo::default(),
        theme: UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap(),
    };
    eframe::run_native(
        "Markdown: includes",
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
    fn the_page_shows_the_snippet_files() {
        let doc = parse().expect("every include resolves");
        let codes = RefCell::new(vec![]);
        let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            markdown::render(
                ui,
                "page",
                &doc,
                markdown::Style::new(&theme.light),
                Default::default(),
                |_, element, _| {
                    if let Element::CodeBlock { code, .. } = element {
                        codes.borrow_mut().push(code.to_string());
                    }
                    false
                },
            );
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
        let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
        let mut demo = Demo::default();
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            show(ui, &theme.light, &doc, &mut demo)
        })
        .drop_without_applying_deltas();
    }
}
