//! An outline beside a document, and links the application routes itself.
//!
//! The sidebar lists the pages and the current page's headings, from
//! `Doc::headings()`; clicking a heading calls `markdown::scroll_to_heading`. The
//! document opens no URLs itself (`Options { open_urls: None, .. }`): links to its own
//! headings still scroll, and the application reads `Response::clicked_link` to
//! switch pages for `faq.md` and `faq.md#slug`, and to open Web addresses.
//!
//! Strong text and headings use the font's Bold weight. egui's default fonts have one
//! weight, so the example loads Noto Sans CJK, a variable font with every weight; see
//! "Dynamic fonts" in the README.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
use egui::Ui;
use egui_component::font::{Font, FontWeight};
use egui_component::{
    components::{
        navigation::{Current, Navigation, NavigationItem, NavigationItemStyle},
        scroll_area::ScrollArea,
        text::{Text, TextStyle},
    },
    markdown,
    theme::UiTheme,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Guide,
    Faq,
}

impl Page {
    const ALL: [Page; 2] = [Page::Guide, Page::Faq];

    fn title(self) -> &'static str {
        match self {
            Page::Guide => "Guide",
            Page::Faq => "FAQ",
        }
    }

    /// The page a relative link names, such as `faq.md`.
    fn from_file(file: &str) -> Option<Self> {
        match file {
            "guide.md" => Some(Page::Guide),
            "faq.md" => Some(Page::Faq),
            _ => None,
        }
    }

    fn source(self) -> &'static str {
        match self {
            Page::Guide => include_str!("guide.md"),
            Page::Faq => include_str!("faq.md"),
        }
    }
}

struct App {
    /// Every page, parsed once.
    docs: Vec<markdown::Doc>,
    page: Page,
    /// The heading to scroll to once the current page is drawn.
    scroll_to: Option<String>,
    /// The heading last chosen in the outline, marked as the current location.
    current_heading: Option<String>,
}

impl App {
    fn new() -> Self {
        Self {
            docs: Page::ALL.map(parse).into(),
            page: Page::Guide,
            scroll_to: None,
            current_heading: None,
        }
    }

    fn doc(&self) -> &markdown::Doc {
        &self.docs[self.page as usize]
    }

    /// Follows a link the document reported: another page, a heading of another page,
    /// or a Web address. Links to the page's own headings have already scrolled.
    fn follow(&mut self, ctx: &egui::Context, url: &str) {
        if let Some(slug) = url.strip_prefix('#') {
            self.current_heading = Some(slug.to_owned());
            return;
        }
        let (file, slug) = url.split_once('#').unwrap_or((url, ""));
        if let Some(page) = Page::from_file(file) {
            self.page = page;
            self.scroll_to = Some(slug.to_owned()).filter(|s| !s.is_empty());
            self.current_heading = self.scroll_to.clone();
        } else if url.starts_with("https://") {
            ctx.open_url(egui::OpenUrl::new_tab(url));
        }
    }

    fn show(&mut self, ui: &mut Ui) {
        egui::Panel::left("outline")
            .exact_size(220.0)
            .resizable(false)
            .show(ui, |ui| self.sidebar(ui));
        egui::CentralPanel::default().show(ui, |ui| self.document(ui));
    }

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.add_space(8.0);
        Navigation::new("Pages").show(ui, |ui| {
            for page in Page::ALL {
                let item = NavigationItem::new(page.title()).current(page == self.page);
                if ui.add(item).clicked() {
                    self.page = page;
                    self.current_heading = None;
                }
            }
        });
        ui.add_space(16.0);
        let theme = egui_component::theme::current(ui);
        let label = TextStyle {
            font: Font::new(theme.text_size.sm, FontWeight::Regular),
            color: theme.colors.fg.subtle,
            ..TextStyle::builder().build(ui)
        };
        // Inset as far as the items' text.
        ui.horizontal(|ui| {
            ui.add_space(f32::from(
                NavigationItemStyle::builder().build(ui).inner_margin.left,
            ));
            ui.add(Text::new("On this page").style(label));
        });
        ui.add_space(4.0);
        let mut chosen = None;
        Navigation::new("On this page").show(ui, |ui| {
            for heading in self.doc().headings() {
                // Indented by level; `#` is the page's title.
                let style = NavigationItemStyle {
                    min_height: 28.0,
                    inner_margin: egui::Margin::symmetric(12 * heading.level as i8, 0),
                    ..NavigationItemStyle::builder().build(ui)
                };
                let current = self.current_heading.as_deref() == Some(heading.slug.as_str());
                let item = NavigationItem::new(&heading.text)
                    .current(current)
                    .current_kind(Current::Location)
                    .style(style);
                if ui.add(item).clicked() {
                    chosen = Some(heading.slug.clone());
                }
            }
        });
        if let Some(slug) = chosen {
            self.current_heading = Some(slug.clone());
            self.scroll_to = Some(slug);
        }
    }

    fn document(&mut self, ui: &mut Ui) {
        let mut clicked = None;
        let mut doc_id = None;
        // One scroll area per page, so each keeps its own position.
        ScrollArea::vertical()
            .id_salt(self.page.title())
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let options = markdown::Options {
                    open_urls: None,
                    ..Default::default()
                };
                let response = markdown::Markdown::new("doc", self.doc())
                    .options(options)
                    .show(ui);
                clicked = response.clicked_link;
                doc_id = Some(response.response.id);
            });
        // A page that was just switched to has an id only once drawn, so the request
        // goes out after drawing, for the next frame.
        if let (Some(id), Some(slug)) = (doc_id, self.scroll_to.take()) {
            markdown::scroll_to_heading(ui.ctx(), id, &slug);
            ui.ctx().request_repaint();
        }
        if let Some(url) = clicked {
            self.follow(ui.ctx(), &url);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

fn parse(page: Page) -> markdown::Doc {
    markdown::Doc::parse(page.source(), Default::default()).expect("the pages are valid Markdown")
}

fn main() -> eframe::Result {
    let app = App::new();
    eframe::run_native(
        "Markdown: outline",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([820.0, 640.0]),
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

    fn app() -> App {
        App::new()
    }

    #[test]
    fn every_relative_link_names_a_page_and_heading() {
        let app = app();
        for page in Page::ALL {
            for line in page.source().lines() {
                for (_, rest) in line.match_indices("](").map(|(i, _)| line.split_at(i + 2)) {
                    let url = &rest[..rest.find(')').unwrap()];
                    if url.starts_with("https://") {
                        continue;
                    }
                    let (file, slug) = url.split_once('#').unwrap_or((url, ""));
                    let target = if file.is_empty() {
                        page
                    } else {
                        Page::from_file(file).unwrap_or_else(|| panic!("{url}: no such page"))
                    };
                    let headings = app.docs[target as usize].headings();
                    assert!(
                        slug.is_empty() || headings.iter().any(|h| h.slug == slug),
                        "{url}: no such heading"
                    );
                }
            }
        }
    }

    #[test]
    fn links_switch_pages_and_scroll() {
        let mut app = app();
        let ctx = egui::Context::default();
        app.follow(&ctx, "faq.md#which-features-do-i-need");
        assert_eq!(app.page, Page::Faq);
        assert_eq!(app.scroll_to.as_deref(), Some("which-features-do-i-need"));
        ctx.run_ui(Default::default(), |ui| app.show(ui))
            .drop_without_applying_deltas();
        assert_eq!(app.scroll_to, None, "the request went out once drawn");

        app.follow(&ctx, "guide.md");
        assert_eq!(app.page, Page::Guide);
        assert_eq!(app.scroll_to, None);
    }
}
