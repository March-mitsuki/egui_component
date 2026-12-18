//! A Markdown editor with a live preview: the source on the left, the document on the
//! right.
//!
//! The document is parsed only when the text changes and drawn every frame, so a
//! long document costs nothing while it is not edited. A text that does not parse
//! keeps the last document that did, and shows the error with its line.
//!
//! Strong text and headings use the font's Bold weight. egui's default fonts have one
//! weight, so the example loads Noto Sans CJK, a variable font with every weight; see
//! "Dynamic fonts" in the README.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
use egui::Ui;
use egui_component::{
    components::{scroll_area, text, text_edit},
    font::weight::FontWeight,
    markdown,
    theme::{Theme, UiTheme},
};

struct Editor {
    source: String,
    /// The last source that parsed.
    doc: markdown::Doc,
    /// Why the current source does not parse, if it does not.
    error: Option<markdown::Error>,
}

impl Editor {
    fn new(source: &str) -> Self {
        let mut editor = Self {
            source: source.to_owned(),
            doc: markdown::Doc::parse("", Default::default()).unwrap(),
            error: None,
        };
        editor.parse();
        editor
    }

    /// Parses the source again. Call it when the text changed, not every frame.
    fn parse(&mut self) {
        match markdown::Doc::parse(&self.source, Default::default()) {
            Ok(doc) => {
                self.doc = doc;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }
}

struct App {
    editor: Editor,
    theme: UiTheme,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let theme = if ui.visuals().dark_mode {
            &self.theme.dark
        } else {
            &self.theme.light
        };
        show(ui, theme, &mut self.editor);
    }
}

fn show(ui: &mut Ui, theme: &Theme, editor: &mut Editor) {
    cjk_font::apply(ui.ctx());
    egui::Panel::left("source")
        .resizable(true)
        .default_size(ui.available_width() / 2.0)
        .show(ui, |ui| source(ui, theme, editor));
    egui::CentralPanel::default().show(ui, |ui| preview(ui, theme, editor));
}

fn source(ui: &mut Ui, theme: &Theme, editor: &mut Editor) {
    ui.add_space(8.0);
    if let Some(error) = &editor.error {
        let style = text::Style::new(theme).color(theme.colors.red.normal());
        text::render(ui, &error.to_string(), style, Default::default());
        ui.add_space(8.0);
    }
    scroll_area::render(
        ui,
        "source",
        scroll_area::ScrollAxes::Vertical,
        |ui| {
            // As tall as its text: the scroll area scrolls it, not the editor.
            let rows = editor.source.lines().count() + 1;
            let style = text_edit::Style::new_outline_sm(theme)
                .text_size(13.0)
                .max_rows(None);
            let options = text_edit::Options {
                is_invalid: editor.error.is_some(),
                aria_label: Some("Markdown source"),
                multiline: Some(rows),
                ..Default::default()
            };
            let response = text_edit::render(ui, &mut editor.source, style, options);
            if response.changed() {
                editor.parse();
            }
        },
        scroll_area::Style::new(theme).auto_shrink([false, false]),
        Default::default(),
    );
}

fn preview(ui: &mut Ui, theme: &Theme, editor: &Editor) {
    if let Some(title) = editor.doc.front_matter_value("title") {
        let style = text::Style::new(theme)
            .size(theme.text_size.sm)
            .font_weight(FontWeight::Bold)
            .color(theme.colors.fg.subtle);
        text::render(ui, title, style, Default::default());
        ui.separator();
    }
    scroll_area::render(
        ui,
        "preview",
        scroll_area::ScrollAxes::Vertical,
        |ui| {
            markdown::render(
                ui,
                "preview",
                &editor.doc,
                markdown::Style::new(theme),
                Default::default(),
                |_, _, _| false,
            );
        },
        scroll_area::Style::new(theme).auto_shrink([false, false]),
        Default::default(),
    );
}

fn main() -> eframe::Result {
    let app = App {
        editor: Editor::new(include_str!("start.md")),
        theme: UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap(),
    };
    eframe::run_native(
        "Markdown: live editor",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 720.0]),
            ..Default::default()
        },
        Box::new(move |_| Ok(Box::new(app))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_start_text_parses_and_draws() {
        let mut editor = Editor::new(include_str!("start.md"));
        assert_eq!(editor.error, None);
        assert_eq!(editor.doc.front_matter_value("title"), Some("Live editor"));
        let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| show(ui, &theme.light, &mut editor))
            .drop_without_applying_deltas();
    }

    #[test]
    fn an_error_keeps_the_last_document() {
        let mut editor = Editor::new("---\ntitle: Kept\n---\n\n# Kept\n");
        editor.source = "---\nno colon here\n---\n\n# Lost\n".to_owned();
        editor.parse();
        let error = editor.error.as_ref().expect("the front matter is invalid");
        assert_eq!(error.line, 2);
        assert_eq!(editor.doc.headings()[0].text, "Kept");

        editor.source = "# Fixed\n".to_owned();
        editor.parse();
        assert_eq!(editor.error, None);
        assert_eq!(editor.doc.headings()[0].text, "Fixed");
    }
}
