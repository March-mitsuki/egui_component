//! Component mapping, as MDX's `components`: the last argument of `markdown::render`
//! draws chosen elements its own way, and `children.show(ui)` draws what they contain.
//!
//! The mapping is a `Fn`, because `children.show` calls it again for the blocks inside.
//! State it changes, here the counter's clicks, goes in a `Cell` or `RefCell`.
//!
//! Strong text and headings use the font's Bold weight. egui's default fonts have one
//! weight, so the example loads Noto Sans CJK, a variable font with every weight; see
//! "Dynamic fonts" in the README.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
use std::cell::Cell;

use egui::Ui;
use egui_component::{
    components::{button, code, scroll_area, separator, text},
    markdown::{self, Alert, Children, Element},
    theme::{Theme, UiTheme},
};

struct App {
    doc: markdown::Doc,
    theme: UiTheme,
    clicks: u32,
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
                    show(ui, theme, &self.doc, &mut self.clicks);
                },
                scroll_area::Style::new(theme).auto_shrink([false, false]),
                Default::default(),
            );
        });
    }
}

fn show(ui: &mut Ui, theme: &Theme, doc: &markdown::Doc, clicks: &mut u32) {
    cjk_font::apply(ui.ctx());
    // A `Cell` over the state, so the `Fn` mapping can change it.
    let clicks = Cell::from_mut(clicks);
    markdown::render(
        ui,
        "page",
        doc,
        markdown::Style::new(theme),
        markdown::Options::default(),
        |ui, element, children| map(ui, theme, clicks, element, children),
    );
}

/// Draws the elements this page maps, and returns `false` for the rest, which are
/// then drawn the default way.
fn map(
    ui: &mut Ui,
    theme: &Theme,
    clicks: &Cell<u32>,
    element: &Element<'_>,
    children: &mut Children<'_>,
) -> bool {
    match element {
        Element::Heading { level: 2, .. } => heading(ui, children),
        Element::CodeBlock { lang, code } => code_block(ui, theme, *lang, code),
        Element::BlockQuote {
            kind: Some(Alert::Warning),
        } => callout(ui, theme, children),
        Element::Html { source } if source.starts_with("<counter") => counter(ui, theme, clicks),
        _ => return false,
    }
    true
}

/// The default heading, with a rule under it.
fn heading(ui: &mut Ui, children: &mut Children<'_>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        children.show(ui);
        separator::render(ui, 1.0);
    });
}

/// A code block with a bar showing its language and a Copy button.
fn code_block(ui: &mut Ui, theme: &Theme, lang: Option<&str>, source: &str) {
    egui::Frame::new()
        .fill(theme.colors.bg.subtle)
        .stroke(egui::Stroke::new(1.0, theme.colors.gray.l3))
        .corner_radius(theme.corner_radius.md as u8)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(12, 6))
                .show(ui, |ui| {
                    // A row as tall as the button, with the language centered beside it.
                    let row = egui::Layout::left_to_right(egui::Align::Center);
                    let size = egui::vec2(ui.available_width(), 24.0);
                    ui.allocate_ui_with_layout(size, row, |ui| {
                        let label = text::Style::new(theme)
                            .size(theme.text_size.sm)
                            .color(theme.colors.fg.subtle);
                        text::render(ui, lang.unwrap_or("text"), label, Default::default());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let copy = button::Style::new_ghost_sm(theme);
                            if button::render(ui, "Copy", copy, Default::default()).clicked() {
                                ui.ctx().copy_text(source.to_owned());
                            }
                        });
                    });
                });
            separator::render(ui, 1.0);
            egui::Frame::new().inner_margin(12).show(ui, |ui| {
                scroll_area::render(
                    ui,
                    source,
                    scroll_area::ScrollAxes::Horizontal,
                    |ui| {
                        let style = code::Style::new(theme).size(theme.text_size.sm);
                        code::render(
                            ui,
                            &mut &*source,
                            lang.unwrap_or(""),
                            style,
                            Default::default(),
                        );
                    },
                    scroll_area::Style::new(theme),
                    Default::default(),
                );
            });
        });
}

/// A warning as a filled card; its content is still drawn by the document.
fn callout(ui: &mut Ui, theme: &Theme, children: &mut Children<'_>) {
    egui::Frame::new()
        .fill(theme.colors.yellow.l1)
        .stroke(egui::Stroke::new(1.0, theme.colors.yellow.l4))
        .corner_radius(theme.corner_radius.md as u8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let title = text::Style::new(theme)
                .font_weight(egui_component::font::weight::FontWeight::Bold)
                .color(theme.colors.yellow.l8);
            text::render(ui, "Heads up", title, Default::default());
            children.show(ui);
        });
}

/// `<counter />`: a tag of the page's own, drawn as a button.
fn counter(ui: &mut Ui, theme: &Theme, clicks: &Cell<u32>) {
    let label = format!("Clicked {} times", clicks.get());
    let style = button::Style::new_outline_sm(theme);
    if button::render(ui, &label, style, Default::default()).clicked() {
        clicks.set(clicks.get() + 1);
    }
}

fn parse() -> markdown::Doc {
    markdown::Doc::parse(include_str!("page.md"), Default::default())
        .expect("page.md is valid Markdown")
}

fn main() -> eframe::Result {
    let app = App {
        doc: parse(),
        theme: UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap(),
        clicks: 0,
    };
    eframe::run_native(
        "Markdown: component mapping",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 820.0]),
            ..Default::default()
        },
        Box::new(move |_| Ok(Box::new(app))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn theme() -> Theme {
        UiTheme::from_json_bytes(include_bytes!("../theme.json"))
            .unwrap()
            .light
    }

    #[test]
    fn the_page_maps_four_kinds_of_element() {
        let doc = parse();
        let theme = theme();
        let clicks = Cell::new(0);
        let mapped = RefCell::new(vec![]);
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            markdown::render(
                ui,
                "page",
                &doc,
                markdown::Style::new(&theme),
                Default::default(),
                |ui, element, children| {
                    let drawn = map(ui, &theme, &clicks, element, children);
                    if drawn {
                        mapped.borrow_mut().push(format!("{element:?}"));
                    }
                    drawn
                },
            );
        })
        .drop_without_applying_deltas();
        let mapped = mapped.into_inner();
        let count = |prefix: &str| mapped.iter().filter(|m| m.starts_with(prefix)).count();
        assert_eq!(count("Heading"), 4, "every h2");
        assert_eq!(count("CodeBlock"), 1);
        assert_eq!(count("BlockQuote"), 1, "the warning, not the plain quote");
        assert_eq!(count("Html"), 1, "<counter />, not <unknown-tag />");
    }

    #[test]
    fn the_counter_counts_clicks() {
        let theme = theme();
        let clicks = Cell::new(0);
        let ctx = egui::Context::default();
        let mut center = egui::Pos2::ZERO;
        for pressed in [None, Some(true), Some(false)] {
            let events = pressed.map_or(vec![], |pressed| {
                vec![
                    egui::Event::PointerMoved(center),
                    egui::Event::PointerButton {
                        pos: center,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]
            });
            let input = egui::RawInput {
                events,
                ..Default::default()
            };
            ctx.run_ui(input, |ui| {
                counter(ui, &theme, &clicks);
                center = ui.min_rect().center();
            })
            .drop_without_applying_deltas();
        }
        assert_eq!(clicks.get(), 1);
    }
}
