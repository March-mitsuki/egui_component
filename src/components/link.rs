//! A link: text, or a button's look, that opens a URL when clicked, and that screen
//! readers announce as a link.
//!
//! ```no_run
//! # fn show(ui: &mut egui::Ui, theme: &egui_component::theme::Theme) {
//! use egui_component::components::{button, link};
//!
//! link::render(ui, "Docs", "https://example.com/docs", link::Style::new(theme), Default::default());
//! // Opened in a new browser tab on the Web.
//! let options = link::Options::default().open(Some(link::Target::NewTab));
//! link::render(ui, "GitHub", "https://github.com", link::Style::new(theme), options);
//! // A link that looks like any `button` style.
//! let style = link::Style::button(button::Style::new_ghost_md(theme));
//! link::render(ui, "Changelog", "https://example.com/changelog", style, Default::default());
//! // Not opened: route it yourself from the response.
//! let options = link::Options::default().open(None);
//! if link::render(ui, "Settings", "/settings", link::Style::new(theme), options).clicked() {
//!     // router.push("/settings")
//! }
//! # }
//! ```
use egui::{
    Color32, CornerRadius, FontId, ImageSource, Response, Sense, Stroke, Ui, WidgetInfo,
    text::{LayoutJob, TextFormat},
};

use super::{button, focus};
use crate::{
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    font::weight::FontWeight,
    theme::{FocusRing, Theme},
};

/// Where a clicked link opens, as HTML's `target`.
///
/// It matters on the Web: `SameTab` (`_self`) replaces the page, and with it a running
/// egui app; `NewTab` (`_blank`) keeps it. Native apps open every link in the system
/// browser, so both do the same there. A click with a modifier key held, such as Cmd or
/// Ctrl, always opens a new tab, as in browsers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Target {
    /// HTML's `_self`.
    #[default]
    SameTab,
    /// HTML's `_blank`.
    NewTab,
}

/// When the text of a link is underlined.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Underline {
    #[default]
    Always,
    /// While the pointer is over the link or it has keyboard focus.
    Hover,
    Never,
}

#[derive(Clone)]
pub struct Style {
    pub color: Color32,
    /// The color while the pointer is over the link or it has keyboard focus.
    pub hover_color: Color32,
    pub size: f32,
    pub font_family: String,
    pub font_weight: FontWeight,
    pub underline: Underline,
    /// An icon after the text, such as an arrow for a link that leaves the app; drawn in
    /// the text's color.
    pub icon_right: Option<ImageSource<'static>>,
    /// Space between the text and `icon_right`.
    pub gap: f32,
    pub focus_ring: FocusRing,
    /// Draws the link as this button instead, and the fields above are not used. Build
    /// it with [`Style::button`].
    pub button: Option<button::Style>,
}

impl Style {
    /// A link in the theme's blue, always underlined, for links among text.
    pub fn new(theme: &Theme) -> Self {
        Self {
            color: theme.colors.blue.normal(),
            hover_color: theme.colors.blue.l7,
            size: theme.text_size.md,
            font_family: DEFAULT_FONT_FAMILY_ALIAS.to_string(),
            font_weight: FontWeight::Regular,
            underline: Underline::Always,
            icon_right: None,
            gap: 4.0,
            focus_ring: theme.focus_ring,
            button: None,
        }
    }

    /// A quieter link in the text's own color, underlined only on hover, for
    /// navigation and footers.
    pub fn new_subtle(theme: &Theme) -> Self {
        Self {
            color: theme.colors.fg.subtle,
            hover_color: theme.colors.fg.base,
            underline: Underline::Hover,
            ..Self::new(theme)
        }
    }

    /// A link drawn as `style`, any of `button`'s styles, such as
    /// `button::Style::new_ghost_md(theme)`. It is still a link: it opens its URL, and
    /// screen readers announce a link.
    pub fn button(style: button::Style) -> Self {
        Self {
            color: style.palette.text_color,
            hover_color: style.palette.text_color,
            size: style.text_size,
            font_family: DEFAULT_FONT_FAMILY_ALIAS.to_string(),
            font_weight: FontWeight::Regular,
            underline: Underline::Never,
            icon_right: None,
            gap: style.gap,
            focus_ring: style.focus_ring,
            button: Some(style),
        }
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = color;
        self
    }
    pub fn hover_color(mut self, hover_color: Color32) -> Self {
        self.hover_color = hover_color;
        self
    }
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
    pub fn font_family(mut self, font_family: String) -> Self {
        self.font_family = font_family;
        self
    }
    pub fn font_weight(mut self, font_weight: FontWeight) -> Self {
        self.font_weight = font_weight;
        self
    }
    pub fn underline(mut self, underline: Underline) -> Self {
        self.underline = underline;
        self
    }
    /// An icon after the text. For a button-styled link, set the button's `icon_right`
    /// instead.
    pub fn icon_right(mut self, icon: ImageSource<'static>) -> Self {
        self.icon_right = Some(icon);
        self
    }
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// Where a click opens the link. `None` opens nothing: read `clicked()` from the
    /// returned `Response` to handle it yourself, such as a route inside the app.
    /// Defaults to `Some(Target::SameTab)`, as HTML's links.
    pub open: Option<Target>,
    /// Screen-reader name, like `aria-label`; never drawn. `None` (default) uses the text.
    pub aria_label: Option<&'a str>,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            open: Some(Target::SameTab),
            aria_label: None,
        }
    }
}

impl<'a> Options<'a> {
    pub fn open(mut self, open: Option<Target>) -> Self {
        self.open = open;
        self
    }
    /// Name the link for screen readers when its text alone is unclear, e.g. "Read more
    /// about pricing" for one of many "Read more" links.
    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }
}

/// Draws a link to `href` and opens it when clicked, by mouse or by Enter on keyboard
/// focus. `clicked()` on the returned response is true either way.
pub fn render(ui: &mut Ui, text: &str, href: &str, style: Style, options: Options<'_>) -> Response {
    let response = match style.button {
        Some(button) => {
            let button_options = button::Options {
                aria_label: options.aria_label,
                ..Default::default()
            };
            button::draw(ui, text, button, button_options, true, egui::Role::Link)
        }
        None => text_link(ui, text, &style, options),
    };
    if response.clicked()
        && let Some(target) = options.open
    {
        open(ui, href, target);
    }
    response
}

fn text_link(ui: &mut Ui, text: &str, style: &Style, options: Options<'_>) -> Response {
    let family =
        FONT_MANAGER.get_egui_font_family(ui.ctx(), &style.font_family, style.font_weight, false);
    let font_id = FontId::new(style.size, family);
    let layout = |ui: &Ui, color: Color32, underline: bool| {
        let mut job = LayoutJob::default();
        let format = TextFormat {
            font_id: font_id.clone(),
            color,
            underline: if underline {
                Stroke::new(1.0, color)
            } else {
                Stroke::NONE
            },
            ..Default::default()
        };
        job.append(text, 0.0, format);
        ui.fonts_mut(|fonts| fonts.layout_job(job))
    };
    let galley = layout(ui, style.color, style.underline == Underline::Always);
    let icon_size = style.size;
    let icon_width = if style.icon_right.is_some() {
        style.gap + icon_size
    } else {
        0.0
    };
    let size = egui::vec2(galley.size().x + icon_width, galley.size().y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        WidgetInfo::labeled(
            egui::Role::Link,
            ui.is_enabled(),
            options.aria_label.unwrap_or(text),
        )
    });
    if ui.is_rect_visible(rect) {
        let active = response.hovered() || response.has_focus();
        let galley = if active {
            layout(ui, style.hover_color, style.underline != Underline::Never)
        } else {
            galley
        };
        let color = if active {
            style.hover_color
        } else {
            style.color
        };
        let text_pos = rect.left_top();
        if let Some(icon) = &style.icon_right {
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(
                    text_pos.x + galley.size().x + style.gap + icon_size / 2.0,
                    rect.center().y,
                ),
                egui::vec2(icon_size, icon_size),
            );
            egui::Image::new(icon.clone())
                .tint(color)
                .paint_at(ui, icon_rect);
        }
        ui.painter().galley(text_pos, galley, color);
        focus::ring(ui, &response, rect, CornerRadius::same(2), style.focus_ring);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Opens `href` in `target`, or in a new tab while a modifier key is held.
pub(crate) fn open(ui: &Ui, href: &str, target: Target) {
    let new_tab = target == Target::NewTab || ui.input(|i| i.modifiers.any());
    ui.ctx().open_url(egui::OpenUrl {
        url: href.to_owned(),
        new_tab,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::UiTheme;
    use egui::{Event, Key, Modifiers, PointerButton, RawInput};

    fn theme() -> Theme {
        UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light
    }

    /// Clicks the link drawn by `draw` once; returns the URLs egui was asked to open.
    fn click(mut draw: impl FnMut(&mut Ui) -> Response) -> (bool, Vec<egui::OpenUrl>) {
        let ctx = egui::Context::default();
        let mut center = egui::Pos2::ZERO;
        let (mut clicked, mut opened) = (false, vec![]);
        for pressed in [None, Some(true), Some(false)] {
            let events = pressed.map_or(vec![], |pressed| {
                vec![
                    Event::PointerMoved(center),
                    Event::PointerButton {
                        pos: center,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ]
            });
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let response = draw(ui);
                    center = response.rect.center();
                    clicked |= response.clicked();
                },
            );
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::OpenUrl(url) = command {
                    opened.push(url);
                }
            }
        }
        (clicked, opened)
    }

    #[test]
    fn a_click_opens_the_url_in_its_target() {
        let theme = theme();
        let (clicked, opened) = click(|ui| {
            render(
                ui,
                "Docs",
                "https://example.com",
                Style::new(&theme),
                Default::default(),
            )
        });
        assert!(clicked);
        assert_eq!(opened, [egui::OpenUrl::same_tab("https://example.com")]);

        let options = Options::default().open(Some(Target::NewTab));
        let style = Style::button(button::Style::new_ghost_md(&theme));
        let (_, opened) =
            click(|ui| render(ui, "Docs", "https://example.com", style.clone(), options));
        assert_eq!(opened, [egui::OpenUrl::new_tab("https://example.com")]);
    }

    #[test]
    fn without_open_a_click_is_only_reported() {
        let theme = theme();
        let options = Options::default().open(None);
        let (clicked, opened) =
            click(|ui| render(ui, "Settings", "/settings", Style::new(&theme), options));
        assert!(clicked);
        assert!(opened.is_empty());
    }

    #[test]
    fn links_are_announced_as_links_and_open_with_enter() {
        let theme = theme();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut opened = vec![];
        let key = |key: Key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let mut links = vec![];
        for events in [vec![], vec![key(Key::Tab)], vec![key(Key::Enter)]] {
            let mut output = ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let options = Options::default().aria_label("Read the docs");
                    render(
                        ui,
                        "Docs",
                        "https://example.com",
                        Style::new(&theme),
                        options,
                    );
                    let style = Style::button(button::Style::new_solid_md(&theme));
                    render(
                        ui,
                        "Blog",
                        "https://example.com/blog",
                        style,
                        Default::default(),
                    );
                },
            );
            output.textures_delta.clear();
            for command in output.platform_output.commands {
                if let egui::OutputCommand::OpenUrl(url) = command {
                    opened.push(url.url);
                }
            }
            if let Some(update) = output.platform_output.accesskit_update {
                links = update
                    .nodes
                    .into_iter()
                    .filter(|(_, n)| n.role() == egui::accesskit::Role::Link)
                    .filter_map(|(_, n)| n.label().map(str::to_owned))
                    .collect();
            }
        }
        links.sort();
        assert_eq!(links, ["Blog", "Read the docs"]);
        assert_eq!(opened, ["https://example.com"], "Tab focuses, Enter opens");
    }
}
