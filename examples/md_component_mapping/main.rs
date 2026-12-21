//! Component mapping, as MDX's `components`: `Markdown::map` draws chosen elements its
//! own way, and `children.show(ui)` draws what they contain.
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
use egui_component::font::Font;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        code::{Code, CodeStyle},
        scroll_area::ScrollArea,
        separator::Separator,
        text::{Text, TextStyle},
    },
    font::FontWeight,
    markdown::{self, Alert, Children, Element},
    theme::{ButtonSize, ButtonVariant, UiTheme},
};

struct App {
    doc: markdown::Doc,
    clicks: u32,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical()
                .id_salt("page")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    show(ui, &self.doc, &mut self.clicks);
                });
        });
    }
}

fn show(ui: &mut Ui, doc: &markdown::Doc, clicks: &mut u32) {
    // A `Cell` over the state, so the `Fn` mapping can change it.
    let clicks = Cell::from_mut(clicks);
    markdown::Markdown::new("page", doc)
        .map(|ui, element, children| map(ui, clicks, element, children))
        .show(ui);
}

/// Draws the elements this page maps, and returns `false` for the rest, which are
/// then drawn the default way.
fn map(
    ui: &mut Ui,
    clicks: &Cell<u32>,
    element: &Element<'_>,
    children: &mut Children<'_>,
) -> bool {
    match element {
        Element::Heading { level: 2, .. } => heading(ui, children),
        Element::CodeBlock { lang, code } => code_block(ui, *lang, code),
        Element::BlockQuote {
            kind: Some(Alert::Warning),
        } => callout(ui, children),
        Element::Html { source } if source.starts_with("<counter") => counter(ui, clicks),
        _ => return false,
    }
    true
}

/// The default heading, with a rule under it.
fn heading(ui: &mut Ui, children: &mut Children<'_>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        children.show(ui);
        ui.add(Separator::new());
    });
}

/// A code block with a bar showing its language and a Copy button.
fn code_block(ui: &mut Ui, lang: Option<&str>, source: &str) {
    let theme = egui_component::theme::current(ui);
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
                        let label = TextStyle {
                            font: Font::new(theme.text_size.sm, FontWeight::Regular),
                            color: theme.colors.fg.subtle,
                            ..TextStyle::builder().build(ui)
                        };
                        ui.add(Text::new(lang.unwrap_or("text")).style(label));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let copy = ButtonStyle::builder()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .build(ui);
                            if ui.add(Button::new("Copy").style(copy)).clicked() {
                                ui.ctx().copy_text(source.to_owned());
                            }
                        });
                    });
                });
            ui.add(Separator::new());
            egui::Frame::new().inner_margin(12).show(ui, |ui| {
                ScrollArea::horizontal().id_salt(source).show(ui, |ui| {
                    let style = CodeStyle {
                        size: theme.text_size.sm,
                        ..CodeStyle::builder().build(ui)
                    };
                    ui.add(Code::new(&mut &*source, lang.unwrap_or("")).style(style));
                });
            });
        });
}

/// A warning as a filled card; its content is still drawn by the document.
fn callout(ui: &mut Ui, children: &mut Children<'_>) {
    let theme = egui_component::theme::current(ui);
    egui::Frame::new()
        .fill(theme.colors.yellow.l1)
        .stroke(egui::Stroke::new(1.0, theme.colors.yellow.l4))
        .corner_radius(theme.corner_radius.md as u8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let mut title = TextStyle {
                color: theme.colors.yellow.l8,
                ..TextStyle::builder().build(ui)
            };
            title.font.weight = FontWeight::Bold;
            ui.add(Text::new("Heads up").style(title));
            children.show(ui);
        });
}

/// `<counter />`: a tag of the page's own, drawn as a button.
fn counter(ui: &mut Ui, clicks: &Cell<u32>) {
    let label = format!("Clicked {} times", clicks.get());
    let style = ButtonStyle::builder()
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .build(ui);
    if ui.add(Button::new(label).style(style)).clicked() {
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
        clicks: 0,
    };
    eframe::run_native(
        "Markdown: component mapping",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 820.0]),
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
    use std::cell::RefCell;

    #[test]
    fn the_page_maps_four_kinds_of_element() {
        let doc = parse();
        let clicks = Cell::new(0);
        let mapped = RefCell::new(vec![]);
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
        ctx.run_ui(Default::default(), |ui| {
            markdown::Markdown::new("page", &doc)
                .map(|ui, element, children| {
                    let drawn = map(ui, &clicks, element, children);
                    if drawn {
                        mapped.borrow_mut().push(format!("{element:?}"));
                    }
                    drawn
                })
                .show(ui);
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
        let clicks = Cell::new(0);
        let ctx = egui::Context::default();
        ctx.set_theme(egui::Theme::Light);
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
                counter(ui, &clicks);
                center = ui.min_rect().center();
            })
            .drop_without_applying_deltas();
        }
        assert_eq!(clicks.get(), 1);
    }
}
