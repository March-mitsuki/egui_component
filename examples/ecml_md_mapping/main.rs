//! Markdown in an ECML template, with its elements drawn by ECML components.
//!
//! `page.ecml` writes Markdown inside a `<markdown>` element and previews what you type
//! with `<markdown>{{ source }}</markdown>`. `Builder::markdown_element` maps headings,
//! block quotes and list items (`markdown::ElementKind`) to the components in
//! `elements/`, for both. Their props follow `markdown::Element`'s fields (`level`,
//! `slug`, `kind: Option<Alert>`, `task`), spread from the types in
//! `egui_component/markdown.ecml`; they read the element being drawn, and the default
//! slot draws its content. In native debug builds every file reloads on save.
//!
//! Strong text and headings use the font's Bold weight, so the example loads Noto Sans
//! CJK, a variable font with every weight; see "Dynamic fonts" in the README.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
use egui_component::{components::scroll_area, ecml, markdown::ElementKind, theme::UiTheme};

/// The Markdown typed into the editor.
struct State {
    source: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            source: "## Release checklist\n\n\
                     - [x] write the changelog\n\
                     - [ ] tag the release\n\
                     - plain items keep a bullet\n\n\
                     > [!WARNING]\n\
                     > Callouts pick their color from `kind`, an `Option<Alert>`.\n\n\
                     > A quote without a kind.\n"
                .into(),
        }
    }
}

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
        .model("source", |s| s.source.clone(), |s, v| s.source = v)
        .markdown_element(
            ElementKind::Heading,
            ecml::source!("examples/ecml_md_mapping/elements/heading.ecml"),
        )
        .markdown_element(
            ElementKind::BlockQuote,
            ecml::source!("examples/ecml_md_mapping/elements/callout.ecml"),
        )
        .markdown_element(
            ElementKind::Item,
            ecml::source!("examples/ecml_md_mapping/elements/item.ecml"),
        )
        .load(ecml::source!("examples/ecml_md_mapping/page.ecml"))
}

fn main() -> eframe::Result {
    let app = App {
        state: State::default(),
        view: view().expect("page.ecml is valid"),
        theme: UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap(),
    };
    eframe::run_native(
        "Markdown mapping in ECML — edit examples/ecml_md_mapping/page.ecml",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 900.0]),
            ..Default::default()
        },
        Box::new(move |_| Ok(Box::new(app))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(output: &egui::FullOutput) -> Vec<String> {
        fn collect(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
                _ => {}
            }
        }
        let mut out = vec![];
        for clipped in &output.shapes {
            collect(&clipped.shape, &mut out);
        }
        out
    }

    #[test]
    fn the_page_maps_written_and_typed_markdown() {
        let mut view = view().unwrap_or_else(|e| panic!("{e}"));
        let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
        let mut state = State::default();
        let ctx = egui::Context::default();
        let output = ctx.run_ui(Default::default(), |ui| {
            view.show(ui, &theme.light, &mut state)
        });
        assert!(view.last_error().is_none(), "{:?}", view.last_error());
        let shown = texts(&output);
        output.drop_without_applying_deltas();
        for text in [
            "#try-it",
            "#release-checklist",
            "done",
            "todo",
            "warning",
            "tip",
            "quote",
        ] {
            assert!(shown.iter().any(|t| t == text), "{text:?} in {shown:?}");
        }
    }
}
