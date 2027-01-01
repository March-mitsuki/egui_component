//! The app: the router, the color mode, and which page draws below the header.
use crate::{
    font,
    home::{Home, HomeAction},
    i18n::Locale,
    pages::{self, Doc, DocState, Pages, Section},
    routes::{self, GalleryRoute, Page},
    shell::{self, HeaderAction},
};
use eframe::egui::{self, Margin};
use egui_component::font::Font;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        link::{Link, Target},
        scroll_area::{ScrollArea, ScrollAreaStyle},
        text::{Text, TextStyle},
    },
    font::FontWeight,
    icon::lucide,
    theme::{ButtonSize, ButtonVariant, Theme, UiTheme},
    theme_gen,
};
use egui_component_router::{HistoryMode, Location, NavigationError, Router};

pub struct GalleryApp {
    router: Router<GalleryRoute>,
    /// The site's theme in each of the home page's accent colors; the first is
    /// `theme.json` as it is.
    accents: Vec<UiTheme>,
    /// The accent picked on the home page.
    accent: usize,
    dark: bool,
    pages: Pages,
    doc_state: DocState,
    home: Home,
    /// The theme generator, made the first time it is opened.
    generator: Option<crate::theme_generator::Generator>,
    /// The page drawn last frame, to start a new page at its top.
    last_page: Option<Page>,
    /// Scroll the page to its top on the next frame.
    to_top: bool,
    /// The page and URL fragment last scrolled to, so a fragment that arrives with a
    /// link or from history scrolls to its heading once.
    scrolled_hash: Option<(Page, Option<String>)>,
    /// Where the page's scroll area starts on screen, from the last frame.
    page_top: f32,
    /// Whether the URL was canonicalized, on the first frame.
    canonical: bool,
    /// Whether the color mode was taken from the system's, on the first frame.
    system_mode: bool,
    error: Option<String>,
    #[cfg(feature = "profiling")]
    performance: crate::performance::Performance,
}

impl GalleryApp {
    pub fn new(ui_theme: UiTheme, ctx: &egui::Context) -> Result<Self, NavigationError> {
        let ctx = ctx.clone();
        Ok(Self {
            router: Router::new(GalleryRoute::new(Locale::En, Page::Home), move || {
                ctx.request_repaint()
            })?,
            dark: false,
            accents: accents(&ui_theme),
            accent: 0,
            pages: Pages::default(),
            doc_state: DocState { locale: Locale::En },
            home: Home::new(),
            generator: None,
            last_page: None,
            to_top: true,
            scrolled_hash: None,
            page_top: 0.0,
            canonical: false,
            system_mode: false,
            error: None,
            #[cfg(feature = "profiling")]
            performance: crate::performance::Performance::new(),
        })
    }

    fn go(&mut self, route: GalleryRoute) {
        self.error = self.router.navigate(route).err().map(|e| e.to_string());
    }

    fn render(&mut self, ui: &mut egui::Ui) {
        #[cfg(not(target_arch = "wasm32"))]
        if ui.ctx().input(|i| i.viewport().close_requested()) {
            // Prevents a crash report from the macOS touch bar.
            std::process::exit(0);
        }
        if !self.system_mode {
            // Starts in the system's color mode, such as a browser's
            // `prefers-color-scheme`; the header's button switches it after that.
            self.system_mode = true;
            self.dark = ui.ctx().system_theme() == Some(egui::Theme::Dark);
        }
        let route = self.router.current();
        let locale = route.locale;
        font::use_locale(ui.ctx(), locale);
        crate::code_font::use_locale(ui.ctx(), locale);
        let ui_theme = &self.accents[self.accent];
        // Components such as `Button` read the theme from the context.
        egui_component::set_theme(ui.ctx(), ui_theme.clone());
        let theme = if self.dark {
            ui_theme.dark.clone()
        } else {
            ui_theme.light.clone()
        };
        let mut visuals = if self.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = theme.colors.bg.base;
        // This frame's `ui` too, so components read the new mode at once.
        ui.ctx().set_visuals(visuals.clone());
        *ui.visuals_mut() = visuals;
        if !self.canonical {
            // Old or bare URLs, such as `/`, become `/en` without a history entry.
            self.canonical = true;
            // The fragment stays, as in `/en/components/button#sizes`.
            let location = Location {
                route: route.clone(),
                ..self.router.location()
            };
            self.error = self
                .router
                .set_location(location, HistoryMode::Replace)
                .err()
                .map(|e| e.to_string());
        }
        if self.last_page.as_ref() != Some(&route.page) {
            self.last_page = Some(route.page.clone());
            // A page opened at a section scrolls to it instead.
            self.to_top = self.router.hash().is_none();
        }
        self.doc_state.locale = locale;

        let header = egui::Panel::top("header")
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(theme.colors.bg.base))
            .show(ui, |ui| {
                shell::header(ui, &theme, locale, &route.page, self.dark)
            })
            .inner;
        match header {
            Some(HeaderAction::Go(page)) => self.go(GalleryRoute::new(locale, page)),
            Some(HeaderAction::Locale(locale)) => {
                self.go(GalleryRoute::new(locale, route.page.clone()))
            }
            Some(HeaderAction::ToggleDark) => self.dark = !self.dark,
            #[cfg(feature = "profiling")]
            Some(HeaderAction::TogglePerformance) => self.performance.open ^= true,
            None => {}
        }
        match route.page {
            Page::Home => self.home_page(ui, &theme, locale),
            Page::Doc(doc) => self.document(ui, &theme, locale, doc),
            Page::ThemeGenerator => self.theme_generator(ui, &theme, locale),
            Page::NotFound(path) => self.not_found(ui, &theme, locale, &path),
        }
        if let Some(error) = &self.error {
            egui::Window::new("Navigation error")
                .id(egui::Id::unique("navigation-error"))
                .show(ui.ctx(), |ui| {
                    ui.add(Text::new(error));
                });
        }
        egui_component::toast::draw(ui.ctx());
    }

    fn home_page(&mut self, ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
        let mut action = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.colors.bg.base))
            .show(ui, |ui| {
                let swatches: Vec<_> = self
                    .accents
                    .iter()
                    .map(|t| {
                        let theme = if self.dark { &t.dark } else { &t.light };
                        theme.colors.primary
                    })
                    .collect();
                let home = &mut self.home;
                let accent = self.accent;
                page_scroll(ui, &mut self.to_top, &mut self.page_top, |ui| {
                    action = home.show(ui, theme, locale, accent, &swatches);
                });
            });
        match action {
            Some(HomeAction::Go(page)) => self.go(GalleryRoute::new(locale, page)),
            Some(HomeAction::Accent(accent)) => self.accent = accent,
            None => {}
        }
    }

    /// A page of a section: the section's sidebar, the page, and its outline when they
    /// fit.
    fn document(&mut self, ui: &mut egui::Ui, theme: &Theme, locale: Locale, doc: Doc) {
        let width = ui.available_width();
        let ctx = ui.ctx().clone();
        if width >= 900.0 {
            let clicked = egui::Panel::left("sidebar")
                .exact_size(250.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(egui::Frame::NONE.fill(theme.colors.bg.base))
                .show(ui, |ui| {
                    let mut clicked = None;
                    // Padding inside the viewport, so the scrollbar stays at the edge.
                    let mut style = ScrollAreaStyle::builder().build(ui);
                    style.inner_frame = style.inner_frame.inner_margin(Margin::symmetric(16, 16));
                    ScrollArea::vertical()
                        .id_salt("sidebar")
                        .style(style)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            clicked = shell::sidebar(
                                ui,
                                theme,
                                locale,
                                &mut self.pages,
                                doc.section(),
                                Some(doc),
                            );
                        });
                    clicked
                })
                .inner;
            if let Some(doc) = clicked {
                self.go(GalleryRoute::new(locale, Page::Doc(doc)));
            }
        }

        // The outline: level 2 headings, and the last one scrolled past.
        let (headings, current) = match self.pages.get(locale, doc) {
            Ok(view) => {
                let headings: Vec<(String, String)> = view
                    .markdown()
                    .map(|doc| {
                        doc.headings()
                            .iter()
                            .filter(|h| h.level == 2)
                            .map(|h| (h.slug.clone(), h.text.clone()))
                            .collect()
                    })
                    .unwrap_or_default();
                let tops = pages::heading_tops(&ctx);
                let current = headings
                    .iter()
                    .rfind(|(slug, _)| {
                        tops.get(slug)
                            .is_some_and(|top| *top <= self.page_top + 120.0)
                    })
                    .map(|(slug, _)| slug.clone())
                    .unwrap_or_default();
                (headings, current)
            }
            Err(_) => (vec![], String::new()),
        };
        // A section picked on the page goes into the URL, as a link to it would.
        let mut scroll_to = pages::take_jump(&ctx);
        if width >= 1200.0 {
            let clicked = egui::Panel::right("outline")
                .exact_size(230.0)
                .resizable(false)
                .show_separator_line(false)
                .frame(
                    egui::Frame::NONE
                        .fill(theme.colors.bg.base)
                        .inner_margin(Margin::symmetric(16, 32)),
                )
                .show(ui, |ui| {
                    shell::outline(ui, theme, locale, &headings, &current)
                })
                .inner;
            if clicked.is_some() {
                scroll_to = clicked;
            }
        }
        let page = Page::Doc(doc);
        if let Some(slug) = &scroll_to {
            let hash = (!slug.is_empty()).then_some(slug.as_str());
            self.error = self
                .router
                .set_hash(hash, HistoryMode::Push)
                .err()
                .map(|e| e.to_string());
            self.scrolled_hash = Some((page.clone(), self.router.hash()));
        } else {
            // A fragment from a link, the address bar or history scrolls to its heading.
            let hash = self.router.hash();
            if self.scrolled_hash.as_ref() != Some(&(page.clone(), hash.clone())) {
                self.scrolled_hash = Some((page, hash.clone()));
                scroll_to = hash;
            }
        }
        match scroll_to.as_deref() {
            Some("") => self.to_top = true,
            Some(slug) => {
                if let Ok(view) = self.pages.get(locale, doc) {
                    view.scroll_to_heading(&ctx, slug);
                }
            }
            None => {}
        }

        let mut link = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.colors.bg.base))
            .show(ui, |ui| {
                let pages = &mut self.pages;
                let doc_state = &mut self.doc_state;
                page_scroll(ui, &mut self.to_top, &mut self.page_top, |ui| {
                    column(ui, shell::CONTENT_WIDTH, |ui| {
                        ui.add_space(36.0);
                        page_header(ui, theme, locale, pages, doc);
                        ui.add_space(28.0);
                        match pages.get(locale, doc) {
                            Ok(view) => {
                                if let Some(error) = view.last_error() {
                                    error_note(ui, theme, &error.to_string());
                                }
                                view.show(ui, doc_state);
                                link = view
                                    .clicked_link()
                                    .map(str::to_owned)
                                    .or_else(|| pages::take_action(ui.ctx()));
                            }
                            Err(error) => error_note(ui, theme, &error.to_string()),
                        }
                        ui.add_space(80.0);
                    });
                });
            });
        if let Some(link) = link {
            self.follow(&ctx, locale, doc, &link);
        }
    }

    /// A link clicked in `doc`: another page by its `.md` file, as `button.md` in the
    /// same section or `../components/button.md` in another, a `.txt` file the build
    /// writes, such as `../llms.txt`, or a web address.
    fn follow(&mut self, ctx: &egui::Context, locale: Locale, doc: Doc, link: &str) {
        if link.contains("://") {
            ctx.open_url(egui::OpenUrl::new_tab(link));
        } else if let Some(page) = link_target(doc.section(), link) {
            self.go(GalleryRoute::new(locale, page));
        } else if let Some(path) = crate::routes::text_file_path(locale, doc.section(), link) {
            // A file the build writes beside the pages, such as `llms.txt`.
            ctx.open_url(egui::OpenUrl::new_tab(path));
        } else {
            self.error = Some(format!("No page for the link {link}"));
        }
    }

    fn theme_generator(&mut self, ui: &mut egui::Ui, theme: &Theme, locale: Locale) {
        let base = &self.accents[self.accent];
        let generator = self
            .generator
            .get_or_insert_with(|| crate::theme_generator::Generator::new(base.clone()));
        let mut apply = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.colors.bg.base))
            .show(ui, |ui| {
                page_scroll(ui, &mut self.to_top, &mut self.page_top, |ui| {
                    // The generator has many settings, so it takes the whole width.
                    column(ui, f32::INFINITY, |ui| {
                        ui.add_space(56.0);
                        apply = generator.show(ui, theme, base, locale);
                        ui.add_space(96.0);
                    });
                });
            });
        if let Some(applied) = apply {
            // The site takes the theme in the accent picked on the home page.
            self.accents[self.accent] = applied;
        }
    }

    fn not_found(&mut self, ui: &mut egui::Ui, theme: &Theme, locale: Locale, path: &str) {
        let mut home = false;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.colors.bg.base))
            .show(ui, |ui| {
                column(ui, shell::CONTENT_WIDTH, |ui| {
                    ui.add_space(96.0);
                    ui.add(Text::new(locale.text("error:title")).style(TextStyle {
                        font: Font::new(40.0, FontWeight::Bold),
                        ..TextStyle::builder().build(ui)
                    }));
                    ui.add_space(8.0);
                    ui.add(
                        Text::new(locale.format("error:notFound", &[("path", path)])).style(
                            TextStyle {
                                font: Font::new(17.0, FontWeight::Regular),
                                color: theme.colors.fg.subtle,
                                ..TextStyle::builder().build(ui)
                            },
                        ),
                    );
                    ui.add_space(24.0);
                    home = ui
                        .add(
                            Button::new(locale.text("error:backHome"))
                                .icon_left(lucide::ARROW_LEFT),
                        )
                        .clicked();
                });
            });
        if home {
            self.go(GalleryRoute::new(locale, Page::Home));
        }
    }
}

impl eframe::App for GalleryApp {
    #[cfg(not(feature = "profiling"))]
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.render(ui);
    }

    #[cfg(feature = "profiling")]
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.performance.begin(ui.ctx(), frame.info().cpu_usage);
        self.render(ui);
        self.performance.end(ui.ctx());
    }
}

/// `base` with its primary scale, and the focus ring drawn from it, in each of the
/// home page's accent colors.
fn accents(base: &UiTheme) -> Vec<UiTheme> {
    let seeds = crate::home::ACCENTS.iter().skip(1).map(|(_, seed)| *seed);
    std::iter::once(base.clone())
        .chain(seeds.map(|seed| {
            let generated = theme_gen::generate(
                base,
                theme_gen::Options {
                    seed,
                    ..Default::default()
                },
            );
            let mut theme = base.clone();
            for (theme, generated) in [
                (&mut theme.light, &generated.light),
                (&mut theme.dark, &generated.dark),
            ] {
                theme.colors.primary = generated.colors.primary;
                let width = theme.focus_ring.width;
                theme_gen::apply_focus_ring(theme, None, width);
            }
            theme
        }))
        .collect()
}

/// The page a link in a page of `section` points to: `name.md` is in the same
/// section, `../section/name.md` or `/section/name.md` in another. A `#section` after
/// the file is left out.
fn link_target(section: Section, link: &str) -> Option<Page> {
    let path = link.split('#').next()?;
    if path.trim_end_matches('/').rsplit('/').next() == Some("theme-generator") {
        return Some(Page::ThemeGenerator);
    }
    let file = path.strip_suffix(".md")?;
    let mut parts = file.rsplit('/');
    let slug = parts.next()?;
    let section = match parts.next() {
        None | Some("" | ".") => section,
        Some(dir) => *Section::ALL.iter().find(|s| s.dir() == dir)?,
    };
    Doc::find(section, slug).map(Page::Doc)
}

/// The scroll area every page draws in, started at the top on a new page.
fn page_scroll(
    ui: &mut egui::Ui,
    to_top: &mut bool,
    page_top: &mut f32,
    add: impl FnOnce(&mut egui::Ui),
) {
    *page_top = ui.max_rect().top();
    let mut area = ScrollArea::vertical()
        .id_salt("page")
        .auto_shrink([false, false]);
    if std::mem::take(to_top) {
        area = area.scroll_offset(egui::Vec2::ZERO);
    }
    area.show(ui, add);
}

/// A column at most `max` wide, centered, with a margin on narrow screens.
fn column(ui: &mut egui::Ui, max: f32, add: impl FnOnce(&mut egui::Ui)) {
    let available = ui.available_width();
    let width = (available - 48.0).min(max).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(((available - width) / 2.0).max(0.0));
        ui.vertical(|ui| {
            ui.set_width(width);
            add(ui);
        });
    });
}

/// The section and group, the title and the description, from the page's front
/// matter.
fn page_header(ui: &mut egui::Ui, theme: &Theme, locale: Locale, pages: &mut Pages, doc: Doc) {
    let title = pages.title(locale, doc);
    let description = match pages.get(locale, doc) {
        Ok(view) => pages::front_matter(view, "description")
            .unwrap_or("")
            .to_owned(),
        Err(_) => String::new(),
    };
    shell::eyebrow(
        ui,
        theme,
        &format!(
            "{}  /  {}",
            locale.text(doc.section().key()),
            locale.text(doc.group())
        ),
    );
    ui.add_space(6.0);
    title_row(
        ui,
        title,
        locale.text("common:viewAsMarkdown"),
        routes::markdown_path(locale, doc),
    );
    ui.add_space(8.0);
    ui.add(Text::new(description).style(TextStyle {
        font: Font::new(18.0, FontWeight::Regular),
        color: theme.colors.fg.subtle,
        ..TextStyle::builder().build(ui)
    }));
}

/// The title with the link to the page's Markdown at the right of it, or below it where
/// both do not fit on one line. Returns where each is.
fn title_row(ui: &mut egui::Ui, title: String, label: &str, href: String) -> [egui::Rect; 2] {
    let title_style = TextStyle {
        font: Font::new(40.0, FontWeight::Bold),
        ..TextStyle::builder().build(ui)
    };
    let mut style = ButtonStyle::builder()
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .build(ui);
    // The mark is wide, so a larger square shows it at about text height.
    style.metrics.icon_size = 18.0;

    let text_width = |text: &str, font: &Font| {
        let font = font.font_id(ui.ctx());
        ui.painter()
            .layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
            .size()
            .x
    };
    let metrics = &style.metrics;
    let link_width = text_width(label, &style.font)
        + metrics.icon_size
        + metrics.icon_spacing
        + metrics.inner_margin.sum().x;
    let gap = 16.0;
    let fits = text_width(&title, &title_style.font) + gap + link_width <= ui.available_width();

    let title = Text::new(title).style(title_style);
    let link = Link::new(label, href)
        .button(style)
        .icon_left(egui::include_image!("../assets/icons/markdown.svg"))
        .open(Some(Target::NewTab));
    if fits {
        ui.horizontal(|ui| {
            let title = ui.add(title).rect;
            let right = egui::Layout::right_to_left(egui::Align::Center);
            [title, ui.with_layout(right, |ui| ui.add(link).rect).inner]
        })
        .inner
    } else {
        let title = ui.add(title).rect;
        ui.add_space(8.0);
        [title, ui.add(link).rect]
    }
}

/// A template error, shown above the page; the last valid page stays below it.
fn error_note(ui: &mut egui::Ui, theme: &Theme, message: &str) {
    egui::Frame::NONE
        .fill(theme.colors.red.l0)
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.add(Text::new(message).style(TextStyle {
                font: Font::new(13.0, FontWeight::Regular),
                color: theme.colors.red.l7,
                ..TextStyle::builder().build(ui)
            }));
        });
    ui.add_space(16.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_find_pages_in_their_own_section_or_another() {
        let button = Some(Page::Doc(Doc::Component(pages::Component::Button)));
        assert_eq!(link_target(Section::Components, "button.md"), button);
        assert_eq!(
            link_target(Section::Docs, "../components/button.md"),
            button
        );
        assert_eq!(
            link_target(Section::Docs, "/components/button.md#sizes"),
            button
        );
        assert_eq!(
            link_target(Section::Docs, "./quick-start.md"),
            Doc::find(Section::Docs, "quick-start").map(Page::Doc)
        );
        assert_eq!(
            link_target(Section::Docs, "../theme-generator"),
            Some(Page::ThemeGenerator)
        );
        assert_eq!(link_target(Section::Docs, "button.md"), None);
        assert_eq!(link_target(Section::Docs, "../nowhere/button.md"), None);
    }

    #[test]
    fn the_markdown_link_never_covers_the_title() {
        let theme = UiTheme::from_json_bytes(include_bytes!("../../theme.json")).unwrap();
        let ctx = egui::Context::default();
        egui_component::set_theme(&ctx, theme);
        let layout = |width: f32, title: &str| {
            let mut found = None;
            for _ in 0..2 {
                let mut output = ctx.run_ui(Default::default(), |ui| {
                    ui.set_width(width);
                    let [text, link] =
                        title_row(ui, title.to_owned(), "View as Markdown", "/a.md".to_owned());
                    found = Some((text, link, ui.min_rect()));
                });
                output.textures_delta.clear();
            }
            found.unwrap()
        };
        for title in [
            "Form",
            "Segmented Control",
            "A title too long for a phone's one line",
        ] {
            for width in (200..=900).step_by(10) {
                let (text, link, used) = layout(width as f32, title);
                assert!(!text.intersects(link), "{title} at {width}: {text} {link}");
                assert!(
                    used.width() <= width as f32 + 1.0,
                    "{title} at {width} takes {}",
                    used.width()
                );
            }
        }
        // Next to each other where there is room, one below the other where not.
        let (text, link, _) = layout(720.0, "Segmented Control");
        assert!(link.left() > text.right() && link.y_range().contains(text.center().y));
        let (text, link, _) = layout(342.0, "Segmented Control");
        assert!(link.top() >= text.bottom() && link.left() == text.left());
    }
}
