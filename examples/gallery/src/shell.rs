//! What every page shares: the header, the sidebar, the outline, the logo, and code
//! blocks with a Copy button.
use crate::{
    i18n::Locale,
    pages::{Doc, Pages, Section},
    routes::Page,
};
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke};
use egui_component::font::Font;
use egui_component::{
    components::{
        badge::{Badge, BadgeStyle},
        button::{Button, ButtonStyle},
        code::{Code, CodeStyle},
        icon_button::{IconButton, IconButtonStyle},
        link::{Link, LinkStyle, LinkVariant, Target, Underline},
        menu_button::{MenuButton, MenuStyle},
        navigation::{Current, Navigation, NavigationItem, NavigationItemStyle},
        scroll_area::ScrollArea,
        text::{Text, TextStyle},
    },
    font::FontWeight,
    icon::lucide,
    theme::{BadgeVariant, ButtonSize, ButtonVariant, Theme},
};

/// The widest a page's text runs.
pub const CONTENT_WIDTH: f32 = 780.0;
const GITHUB: &str = "https://github.com/March-mitsuki/egui_component";

/// What the header asks the app to do.
pub enum HeaderAction {
    Go(Page),
    Locale(Locale),
    ToggleDark,
    #[cfg(feature = "profiling")]
    TogglePerformance,
}

/// The line between regions: the header's bottom, cards' borders.
pub fn line(theme: &Theme) -> Color32 {
    theme.colors.gray.l1
}

pub fn header(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    page: &Page,
    dark: bool,
) -> Option<HeaderAction> {
    let mut action = None;
    egui::Frame::NONE
        .inner_margin(Margin::symmetric(24, 12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                let home = ui
                    .scope(|ui| {
                        logo(ui, theme, 28.0);
                        ui.add(
                            Text::new("egui_component")
                                .style(TextStyle {
                                    font: Font::new(16.0, FontWeight::SemiBold),
                                    ..TextStyle::builder().build(ui)
                                })
                                .selectable(false),
                        );
                    })
                    .response
                    .interact(egui::Sense::click());
                if home
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    action = Some(HeaderAction::Go(Page::Home));
                }
                // In a narrow window the pages come first: the version and GitHub give way.
                if ui.max_rect().width() > 900.0 {
                    version_pill(ui);
                }
                ui.add_space(20.0);
                ui.spacing_mut().item_spacing.x = 24.0;
                let on_home = matches!(page, Page::Home);
                if nav_link(ui, theme, locale.text("nav:home"), "/", on_home).clicked() {
                    action = Some(HeaderAction::Go(Page::Home));
                }
                for section in Section::ALL {
                    let current = matches!(page, Page::Doc(doc) if doc.section() == section);
                    let href = format!("/{}", section.dir());
                    if nav_link(ui, theme, locale.text(section.key()), &href, current).clicked() {
                        action = Some(HeaderAction::Go(Page::Doc(section.first())));
                    }
                }
                let on_generator = matches!(page, Page::ThemeGenerator);
                if nav_link(
                    ui,
                    theme,
                    locale.text("nav:themeGenerator"),
                    "/theme-generator",
                    on_generator,
                )
                .clicked()
                {
                    action = Some(HeaderAction::Go(Page::ThemeGenerator));
                }
                // From the right: the color mode, the language, then GitHub.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let icon = if dark { lucide::SUN } else { lucide::MOON };
                    let ghost = IconButtonStyle::builder()
                        .variant(ButtonVariant::Ghost)
                        .build(ui);
                    let toggle =
                        IconButton::new(icon, locale.text("common:toggleDark")).style(ghost);
                    if ui.add(toggle).clicked() {
                        action = Some(HeaderAction::ToggleDark);
                    }
                    #[cfg(feature = "profiling")]
                    {
                        let ghost = IconButtonStyle::builder()
                            .variant(ButtonVariant::Ghost)
                            .build(ui);
                        let toggle = IconButton::new(lucide::ACTIVITY, "Performance").style(ghost);
                        if ui.add(toggle).clicked() {
                            action = Some(HeaderAction::TogglePerformance);
                        }
                    }
                    if let Some(chosen) = language_menu(ui, locale) {
                        action = Some(HeaderAction::Locale(chosen));
                    }
                    ui.add_space(12.0);
                    let mut style = LinkStyle {
                        underline: Underline::Never,
                        ..LinkStyle::builder().variant(LinkVariant::Subtle).build(ui)
                    };
                    style.font.weight = FontWeight::Medium;
                    let github = Link::new("GitHub", GITHUB)
                        .style(style)
                        .icon_right(lucide::SQUARE_ARROW_OUT_UP_RIGHT)
                        .open(Some(Target::NewTab));
                    if ui.available_width() > 80.0 {
                        ui.add(github);
                    }
                });
            });
        });
    // Inside the panel's bottom edge, where the page below cannot paint over it.
    let rect = ui.min_rect();
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, line(theme)),
    );
    action
}

fn version_pill(ui: &mut egui::Ui) {
    let outline = BadgeStyle::builder()
        .variant(BadgeVariant::Outline)
        .build(ui);
    let version = format!("v{}", crate::versions::VERSIONS.component);
    ui.add(Badge::new(version).style(outline));
}

/// A page in the header's navigation: muted, and darker when hovered or current.
fn nav_link(
    ui: &mut egui::Ui,
    theme: &Theme,
    label: &str,
    href: &str,
    current: bool,
) -> egui::Response {
    let color = if current {
        theme.colors.fg.base
    } else {
        theme.colors.fg.subtle
    };
    let style = LinkStyle {
        font: Font::new(14.0, FontWeight::Medium),
        color,
        hover_color: theme.colors.primary.l6,
        underline: Underline::Never,
        ..LinkStyle::builder().build(ui)
    };
    ui.add(Link::new(label, href).style(style).open(None))
}

/// The language menu: an icon button that lists the languages, the current one
/// filled. Returns the one picked.
fn language_menu(ui: &mut egui::Ui, locale: Locale) -> Option<Locale> {
    let mut chosen = None;
    let ghost = IconButtonStyle::builder()
        .variant(ButtonVariant::Ghost)
        .build(ui);
    let trigger =
        ui.add(IconButton::new(lucide::LANGUAGES, locale.text("common:language")).style(ghost));
    let style = MenuStyle {
        align: egui::RectAlign::BOTTOM_END,
        ..MenuStyle::builder().build(ui)
    };
    MenuButton::new(&trigger).style(style).show(|ui| {
        ui.set_width(140.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        for option in Locale::ALL {
            // The current language is filled, as a selected item.
            let variant = if option == locale {
                ButtonVariant::Surface
            } else {
                ButtonVariant::Ghost
            };
            let mut style = ButtonStyle::builder()
                .variant(variant)
                .size(ButtonSize::Sm)
                .build(ui);
            style.font.weight = FontWeight::Regular;
            let button = Button::new(option.native_name())
                .style(style)
                .width(ui.available_width())
                .content_align(egui::Align::Min);
            if ui.add(button).clicked() {
                chosen = Some(option);
            }
        }
    });
    chosen.filter(|chosen| *chosen != locale)
}

/// The logo, drawn: a rounded tile holding the rows of shapes, with the purple pill.
pub fn logo(ui: &mut egui::Ui, theme: &Theme, size: f32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    let unit = size / 100.0;
    let at = |x: f32, y: f32, w: f32, h: f32| {
        egui::Rect::from_min_size(rect.min + egui::vec2(x, y) * unit, egui::vec2(w, h) * unit)
    };
    let radius = |r: f32| CornerRadius::same((r * unit).round() as u8);
    let (tile, shape) = (theme.colors.fg.base, theme.colors.bg.base);
    painter.rect_filled(rect, radius(26.0), tile);
    painter.rect_filled(at(22.0, 20.0, 18.0, 18.0), radius(6.0), shape);
    painter.rect_filled(at(45.0, 20.0, 35.0, 18.0), radius(9.0), shape);
    painter.rect_filled(
        at(22.0, 42.0, 38.0, 17.0),
        radius(8.5),
        theme.colors.primary.l5,
    );
    painter.circle_filled(rect.min + egui::vec2(31.0, 72.0) * unit, 9.0 * unit, shape);
    painter.rect_filled(at(45.0, 63.0, 35.0, 18.0), radius(6.0), shape);
    response
}

/// A small, muted, uppercase-like label above a group.
pub fn eyebrow(ui: &mut egui::Ui, theme: &Theme, label: &str) {
    ui.add(
        Text::new(label)
            .style(TextStyle {
                font: Font::new(12.0, FontWeight::SemiBold),
                color: theme.colors.fg.subtle,
                ..TextStyle::builder().build(ui)
            })
            .selectable(false),
    );
}

/// The pages of `section` by group; returns the one clicked.
pub fn sidebar(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    pages: &mut Pages,
    section: Section,
    current: Option<Doc>,
) -> Option<Doc> {
    let mut clicked = None;
    let docs = section.docs();
    Navigation::new(locale.text(section.key())).show(ui, |ui| {
        for (i, group) in section.groups().into_iter().enumerate() {
            ui.add_space(if i == 0 { 8.0 } else { 28.0 });
            // A muted heading a little larger than the items, starting where their
            // background does.
            ui.horizontal(|ui| {
                ui.add(
                    Text::new(locale.text(group))
                        .style(TextStyle {
                            font: Font::new(theme.text_size.md + 2.0, FontWeight::SemiBold),
                            color: theme.colors.fg.subtle,
                            ..TextStyle::builder().build(ui)
                        })
                        .selectable(false),
                );
            });
            ui.add_space(6.0);
            for doc in docs.iter().filter(|d| d.group() == group) {
                let title = pages.title(locale, *doc);
                if ui
                    .add(NavigationItem::new(title).current(current == Some(*doc)))
                    .clicked()
                {
                    clicked = Some(*doc);
                }
            }
        }
    });
    clicked
}

/// "On this page": the page's top and its level 2 headings. `current` is the slug of
/// the section being read, `""` for the top. Returns the one clicked.
pub fn outline(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    headings: &[(String, String)],
    current: &str,
) -> Option<String> {
    let mut clicked = None;
    eyebrow(ui, theme, locale.text("common:onThisPage"));
    ui.add_space(8.0);
    let mut style = NavigationItemStyle::builder().build(ui);
    style.text.font.size = 13.0;
    style.min_height = 28.0;
    Navigation::new(locale.text("common:onThisPage")).show(ui, |ui| {
        let top = [(String::new(), locale.text("common:overview").to_owned())];
        for (slug, title) in top.iter().chain(headings) {
            let item = NavigationItem::new(title)
                .current(current == slug)
                .current_kind(Current::Location)
                .style(style.clone());
            if ui.add(item).clicked() {
                clicked = Some(slug.clone());
            }
        }
    });
    clicked
}

/// A Copy button for `text`, showing "Copied" for a moment after a click.
pub fn copy_button(ui: &mut egui::Ui, locale: Locale, text: &str, id: egui::Id) -> egui::Response {
    copy_with(ui, text, id, |ui, copied| {
        let (icon, label) = if copied {
            (lucide::CHECK, locale.text("common:copied"))
        } else {
            (lucide::COPY, locale.text("common:copy"))
        };
        let ghost = ButtonStyle::builder()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .build(ui);
        ui.add(Button::new(label).style(ghost).icon_left(icon))
    })
}

/// [`copy_button`] as just its icon, which turns into a check for a moment after a click.
pub fn copy_icon_button(
    ui: &mut egui::Ui,
    locale: Locale,
    text: &str,
    id: egui::Id,
) -> egui::Response {
    copy_with(ui, text, id, |ui, copied| {
        let (icon, label) = if copied {
            (lucide::CHECK, locale.text("common:copied"))
        } else {
            (lucide::COPY, locale.text("common:copy"))
        };
        let ghost = IconButtonStyle::builder()
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .build(ui);
        ui.add(IconButton::new(icon, label).style(ghost))
    })
}

/// Draws a copy button with `draw`, told whether it was clicked in the last moment,
/// and puts `text` on the clipboard when it is clicked.
fn copy_with(
    ui: &mut egui::Ui,
    text: &str,
    id: egui::Id,
    draw: impl FnOnce(&mut egui::Ui, bool) -> egui::Response,
) -> egui::Response {
    let id = id.with("copied");
    let now = ui.input(|i| i.time);
    let copied = ui
        .data(|d| d.get_temp::<f64>(id))
        .is_some_and(|at| now - at < 1.5);
    let response = draw(ui, copied);
    if response.clicked() {
        ui.ctx().copy_text(text.to_owned());
        ui.data_mut(|d| d.insert_temp(id, now));
    }
    if copied {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(250));
    }
    response
}

/// Highlighted code that scrolls sideways when it is wide.
pub fn code_body(ui: &mut egui::Ui, lang: &str, source: &str, id: egui::Id) {
    let lang = match lang {
        // ECML is HTML-shaped, and highlights well as HTML.
        "ecml" => "html",
        // The highlighter knows Rust by its file extension or as "Rust", not "rust".
        "rust" => "rs",
        lang => lang,
    };
    egui::Frame::NONE
        .inner_margin(Margin::symmetric(20, 16))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let style = CodeStyle {
                size: 13.5,
                ..CodeStyle::builder().build(ui)
            };
            ScrollArea::horizontal()
                .id_salt(id.with("code"))
                .show(ui, |ui| {
                    ui.add(Code::new(&mut source.trim_end(), lang).style(style));
                });
        });
}

/// A code block: the language and a Copy button above the code.
pub fn code_card(
    ui: &mut egui::Ui,
    theme: &Theme,
    locale: Locale,
    lang: Option<&str>,
    source: &str,
    id: egui::Id,
) -> egui::Response {
    egui::Frame::NONE
        .fill(theme.colors.bg.subtle)
        .stroke(Stroke::new(1.0, line(theme)))
        .corner_radius(CornerRadius::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            egui::Frame::NONE
                .inner_margin(Margin {
                    left: 16,
                    right: 8,
                    top: 6,
                    bottom: 6,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // As tall as the Copy button, so the language centers on it.
                        ui.set_min_height(theme.button.sm.min_height);
                        ui.add(
                            Text::new(lang.unwrap_or("text"))
                                .style(TextStyle {
                                    font: Font::new(12.0, FontWeight::Regular),
                                    color: theme.colors.fg.subtle,
                                    ..TextStyle::builder().build(ui)
                                })
                                .selectable(false),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            copy_button(ui, locale, source, id);
                        });
                    });
                });
            let rect = ui.min_rect();
            ui.painter()
                .hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, line(theme)));
            code_body(ui, lang.unwrap_or(""), source, id);
        })
        .response
}
