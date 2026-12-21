//! A link: text, or a button's look, that opens a URL when clicked, and that screen
//! readers announce as a link.
//!
//! ```no_run
//! # fn show(ui: &mut egui::Ui) {
//! use egui_component::components::{button::ButtonStyle, link::{Link, LinkStyle, LinkVariant, Target}};
//! use egui_component::theme::{ButtonSize, ButtonVariant};
//!
//! ui.add(Link::new("Docs", "https://example.com/docs"));
//! // Opened in a new browser tab on the Web.
//! ui.add(Link::new("GitHub", "https://github.com").open(Some(Target::NewTab)));
//! // A quieter link, for navigation and footers.
//! let subtle = LinkStyle::builder().variant(LinkVariant::Subtle).build(ui);
//! ui.add(Link::new("Privacy", "https://example.com/privacy").style(subtle));
//! // A link that looks like a button.
//! let ghost = ButtonStyle::builder().variant(ButtonVariant::Ghost).build(ui);
//! ui.add(Link::new("Changelog", "https://example.com/changelog").button(ghost));
//! // Not opened: route it yourself from the response.
//! if ui.add(Link::new("Settings", "/settings").open(None)).clicked() {
//!     // router.push("/settings")
//! }
//! # }
//! ```
use egui::{
    Color32, CornerRadius, FontId, ImageSource, Response, Sense, Stroke, Ui, Widget, WidgetInfo,
    text::{LayoutJob, TextFormat},
};
use std::borrow::Cow;

use super::{
    button::{Button, ButtonStyle},
    focus,
};
use crate::{
    font,
    font::FontWeight,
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

/// The kinds of text link a theme draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LinkVariant {
    /// In the theme's blue, always underlined, for links among text.
    #[default]
    Text,
    /// In the text's own color, underlined only on hover, for navigation and footers.
    Subtle,
}

/// How a text link looks.
#[derive(Clone, Debug, PartialEq)]
pub struct LinkStyle {
    pub color: Color32,
    /// The color while the pointer is over the link or it has keyboard focus.
    pub hover_color: Color32,
    pub size: f32,
    pub font_family: Option<Cow<'static, str>>,
    pub font_weight: FontWeight,
    pub underline: Underline,
    /// Space between the text and an icon after it.
    pub icon_spacing: f32,
    pub focus_ring: FocusRing,
}

style_builder! {
    /// A `variant` link from the theme set with [`set_theme`](crate::set_theme), light
    /// or dark as `ui` is.
    LinkStyle => LinkStyleBuilder {
        /// Which variant; `LinkVariant::Text` unless set.
        variant: LinkVariant = LinkVariant::Text,
        ~ /// The font to draw with, as [`font::set_default`] names
        /// one; the default fonts unless set.
        font_family: Cow<'static, str>,
    }
    |theme, b| LinkStyle {
        font_family: b.font_family,
        ..LinkStyle::of(theme, b.variant)
    }
}

impl LinkStyle {
    /// [`LinkStyle::builder`] for an explicit `theme`.
    pub(crate) fn of(theme: &Theme, variant: LinkVariant) -> Self {
        let (color, hover_color, underline) = match variant {
            LinkVariant::Text => (
                theme.colors.blue.normal(),
                theme.colors.blue.l7,
                Underline::Always,
            ),
            LinkVariant::Subtle => (
                theme.colors.fg.subtle,
                theme.colors.fg.base,
                Underline::Hover,
            ),
        };
        Self {
            color,
            hover_color,
            size: theme.text_size.md,
            font_family: None,
            font_weight: FontWeight::Regular,
            underline,
            icon_spacing: 4.0,
            focus_ring: theme.focus_ring,
        }
    }
}

/// A link to `href`, added with `ui.add(Link::new(text, href))`. It opens `href` when
/// clicked, by mouse or by Enter on keyboard focus; `clicked()` on the response is true
/// either way.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Link<'a> {
    text: String,
    href: String,
    style: Option<LinkStyle>,
    button: Option<ButtonStyle>,
    icon_left: Option<ImageSource<'a>>,
    icon_right: Option<ImageSource<'a>>,
    open: Option<Target>,
    aria_label: Option<String>,
}

impl<'a> Link<'a> {
    pub fn new(text: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            href: href.into(),
            style: None,
            button: None,
            icon_left: None,
            icon_right: None,
            open: Some(Target::SameTab),
            aria_label: None,
        }
    }

    /// How the text link looks; [`LinkVariant::Text`] by default.
    #[inline]
    pub fn style(mut self, style: LinkStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Draws the link as a button of `style` instead of as text. It is still a link: it
    /// opens its URL, and screen readers announce a link.
    #[inline]
    pub fn button(mut self, style: ButtonStyle) -> Self {
        self.button = Some(style);
        self
    }

    /// An icon before the text of a link drawn as a [`button`](Self::button); a text
    /// link draws none.
    #[inline]
    pub fn icon_left(mut self, icon: impl Into<ImageSource<'a>>) -> Self {
        self.icon_left = Some(icon.into());
        self
    }

    /// An icon after the text, such as an arrow for a link that leaves the app; drawn in
    /// the text's color.
    #[inline]
    pub fn icon_right(mut self, icon: impl Into<ImageSource<'a>>) -> Self {
        self.icon_right = Some(icon.into());
        self
    }

    /// Where a click opens the link. `None` opens nothing: read `clicked()` from the
    /// response to handle it yourself, such as a route inside the app. `SameTab` by
    /// default, as HTML's links.
    #[inline]
    pub fn open(mut self, open: Option<Target>) -> Self {
        self.open = open;
        self
    }

    /// Names the link for screen readers when its text alone is unclear, e.g. "Read
    /// more about pricing" for one of many "Read more" links. Never drawn.
    #[inline]
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}

impl Widget for Link<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let response = match self.button {
            Some(style) => {
                let mut button = Button::new(self.text.as_str())
                    .style(style)
                    .role(egui::Role::Link);
                if let Some(icon) = self.icon_left.clone() {
                    button = button.icon_left(icon);
                }
                if let Some(icon) = self.icon_right.clone() {
                    button = button.icon_right(icon);
                }
                if let Some(label) = &self.aria_label {
                    button = button.aria_label(label.as_str());
                }
                ui.add(button)
            }
            None => {
                let style = match &self.style {
                    Some(style) => style.clone(),
                    None => LinkStyle::builder().build(ui),
                };
                text_link(ui, &self, &style)
            }
        };
        if response.clicked()
            && let Some(target) = self.open
        {
            open(ui, &self.href, target);
        }
        response
    }
}

fn text_link(ui: &mut Ui, link: &Link<'_>, style: &LinkStyle) -> Response {
    let text = link.text.as_str();
    let family = font::egui_family(
        ui.ctx(),
        style.font_family.as_deref(),
        style.font_weight,
        false,
    );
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
    let icon_width = if link.icon_right.is_some() {
        style.icon_spacing + icon_size
    } else {
        0.0
    };
    let size = egui::vec2(galley.size().x + icon_width, galley.size().y);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        WidgetInfo::labeled(
            egui::Role::Link,
            ui.is_enabled(),
            link.aria_label.as_deref().unwrap_or(text),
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
        if let Some(icon) = &link.icon_right {
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(
                    text_pos.x + galley.size().x + style.icon_spacing + icon_size / 2.0,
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
    use crate::theme::{ButtonSize, ButtonVariant, UiTheme};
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
        let (clicked, opened) = click(|ui| ui.add(Link::new("Docs", "https://example.com")));
        assert!(clicked);
        assert_eq!(opened, [egui::OpenUrl::same_tab("https://example.com")]);

        let style = ButtonStyle::of(&theme, ButtonVariant::Ghost, None, ButtonSize::Md);
        let (_, opened) = click(|ui| {
            ui.add(
                Link::new("Docs", "https://example.com")
                    .button(style)
                    .open(Some(Target::NewTab)),
            )
        });
        assert_eq!(opened, [egui::OpenUrl::new_tab("https://example.com")]);
    }

    #[test]
    fn without_open_a_click_is_only_reported() {
        let (clicked, opened) = click(|ui| ui.add(Link::new("Settings", "/settings").open(None)));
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
                    ui.add(Link::new("Docs", "https://example.com").aria_label("Read the docs"));
                    let style = ButtonStyle::of(&theme, ButtonVariant::Solid, None, ButtonSize::Md);
                    ui.add(Link::new("Blog", "https://example.com/blog").button(style));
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
