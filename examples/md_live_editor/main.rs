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
use egui_component::font::Font;
use egui_component::{
    components::{
        scroll_area::ScrollArea,
        text::{Text, TextStyle},
        text_edit::{TextEdit, TextEditStyle},
    },
    font::FontWeight,
    markdown,
    theme::{TextEditSize, UiTheme},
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
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        show(ui, &mut self.editor);
    }
}

fn show(ui: &mut Ui, editor: &mut Editor) {
    egui::Panel::left("source")
        .resizable(true)
        .default_size(ui.available_width() / 2.0)
        .show(ui, |ui| source(ui, editor));
    egui::CentralPanel::default().show(ui, |ui| preview(ui, editor));
}

fn source(ui: &mut Ui, editor: &mut Editor) {
    ui.add_space(8.0);
    if let Some(error) = &editor.error {
        let theme = egui_component::theme::current(ui);
        let style = TextStyle {
            color: theme.colors.red.normal(),
            ..TextStyle::builder().build(ui)
        };
        ui.add(Text::new(error.to_string()).style(style));
        ui.add_space(8.0);
    }
    ScrollArea::vertical()
        .id_salt("source")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            // As tall as its text: the scroll area scrolls it, not the editor.
            let rows = editor.source.lines().count() + 1;
            let style = TextEditStyle {
                font: Font::new(13.0, egui_component::font::FontWeight::Regular),
                max_rows: None,
                ..TextEditStyle::builder().size(TextEditSize::Sm).build(ui)
            };
            let invalid = editor.error.is_some();
            let response = ui.add(
                TextEdit::multiline(&mut editor.source)
                    .style(style)
                    .desired_rows(rows)
                    .invalid(invalid)
                    .aria_label("Markdown source"),
            );
            if response.changed() {
                editor.parse();
            }
        });
}

fn preview(ui: &mut Ui, editor: &Editor) {
    if let Some(title) = editor.doc.front_matter_value("title") {
        let theme = egui_component::theme::current(ui);
        let style = TextStyle {
            font: Font::new(theme.text_size.sm, FontWeight::Bold),
            color: theme.colors.fg.subtle,
            ..TextStyle::builder().build(ui)
        };
        ui.add(Text::new(title).style(style));
        ui.separator();
    }
    ScrollArea::vertical()
        .id_salt("preview")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            markdown::Markdown::new("preview", &editor.doc).show(ui);
        });
}

fn main() -> eframe::Result {
    let app = App {
        editor: Editor::new(include_str!("start.md")),
    };
    eframe::run_native(
        "Markdown: live editor",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 720.0]),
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
    fn the_start_text_parses_and_draws() {
        let mut editor = Editor::new(include_str!("start.md"));
        assert_eq!(editor.error, None);
        assert_eq!(editor.doc.front_matter_value("title"), Some("Live editor"));
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
        ctx.run_ui(Default::default(), |ui| show(ui, &mut editor))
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
