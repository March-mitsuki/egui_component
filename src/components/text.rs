//! Text in the theme's font, sizes and colors.
//!
//! ```no_run
//! # fn show(ui: &mut egui::Ui) {
//! use egui_component::components::text::{Text, TextStyle, TextVariant};
//!
//! ui.add(Text::new("Hello"));
//! ui.add(Text::new("Settings").style(TextStyle::builder().variant(TextVariant::Heading).build(ui)));
//! # }
//! ```
use std::borrow::Cow;
use std::sync::Arc;

use egui::{
    Color32, FontSelection, Label, Response, RichText, Sense, Stroke, Ui, Widget, WidgetText,
};

use crate::{
    font::{Font, FontWeight},
    theme::{TextSize, Theme},
};

/// The kinds of text a theme draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextVariant {
    /// The theme's medium size, regular weight.
    #[default]
    Body,
    /// The theme's large size, bold.
    Heading,
}

/// How text looks. Components with a label, such as a checkbox, take one for it.
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    pub color: Color32,
    pub font: Font,
    /// A line under the text, as in egui's `TextFormat`. `Stroke::NONE` draws none.
    pub underline: Stroke,
    /// A line through the text, as in egui's `TextFormat`. `Stroke::NONE` draws none.
    pub strikethrough: Stroke,
    /// Keeps the text on one row and ends it with "…" where it does not fit, as egui's
    /// `Label::truncate`; it wraps otherwise.
    pub truncate: bool,
}

style_builder! {
    /// `variant` text in the foreground color, from the theme set with
    /// [`set_theme`](crate::set_theme), light or dark as `ui` is.
    TextStyle => TextStyleBuilder {
        /// Which variant; `TextVariant::Body` unless set.
        variant: TextVariant = TextVariant::Body,
        ? /// One of the theme's text sizes, over the variant's. Set `font.size` on the
        /// built style for any other.
        size: TextSize,
        ~ /// The font to draw with, as [`set_default`](crate::font::set_default) names
        /// one; the default fonts unless set.
        font_family: Cow<'static, str>,
    }
    |theme, b| TextStyle::of(theme, b.variant)
        .with_size(theme, b.size)
        .with_family(b.font_family)
}

impl TextStyle {
    /// Sets the font size when one is given.
    fn with_size(mut self, theme: &Theme, size: Option<TextSize>) -> Self {
        if let Some(size) = size {
            self.font.size = theme.text_size.get(size);
        }
        self
    }

    /// Sets the font name when one is given.
    fn with_family(mut self, family: Option<Cow<'static, str>>) -> Self {
        if family.is_some() {
            self.font.family = family;
        }
        self
    }

    /// [`TextStyle::builder`] for an explicit `theme`.
    pub(crate) fn of(theme: &Theme, variant: TextVariant) -> Self {
        let (size, weight) = match variant {
            TextVariant::Body => (theme.text_size.md, FontWeight::Regular),
            TextVariant::Heading => (theme.text_size.lg, FontWeight::Bold),
        };
        Self {
            color: theme.colors.fg.base,
            font: Font::new(size, weight),
            underline: Stroke::NONE,
            strikethrough: Stroke::NONE,
            truncate: false,
        }
    }
}

/// Text, added with `ui.add(Text::new(text))`: an egui `Label` in the theme's font.
#[must_use = "You should put this widget in a ui with `ui.add(widget);`"]
pub struct Text {
    text: String,
    style: Option<TextStyle>,
    selectable: Option<bool>,
    sense: Sense,
}

impl Text {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: None,
            selectable: None,
            sense: Sense::hover(),
        }
    }

    /// How it looks; [`TextVariant::Body`] by default.
    #[inline]
    pub fn style(mut self, style: TextStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Whether the text can be selected and copied, as egui's `Label::selectable`. Unless
    /// set, the `ui`'s `style.interaction.selectable_labels` decides, which egui turns on.
    #[inline]
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = Some(selectable);
        self
    }

    /// What the text responds to, as egui's `Label::sense`; `Sense::hover()` by
    /// default, which keeps it inert. Pass `Sense::click()` to make it respond to
    /// clicks, for example `double_clicked()` to start editing it, and also set
    /// `.selectable(false)`: on selectable text a double click selects a word as well.
    /// Clickable text can take keyboard focus, which egui marks with an underline.
    #[inline]
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }
}

impl Widget for Text {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = match self.style {
            Some(style) => style,
            None => TextStyle::builder().build(ui),
        };
        let mut label = Label::new(rich_text(ui, &self.text, &style));
        if let Some(selectable) = self.selectable {
            label = label.selectable(selectable);
        }
        // Hover is egui's own default; leaving it unset keeps egui's screen reader focus.
        if self.sense != Sense::hover() {
            label = label.sense(self.sense);
        }
        if style.truncate {
            label = label.truncate();
        }
        ui.add(label)
    }
}

/// The styled text a [`Text`] draws, for components that lay out text themselves.
/// Lines keep their own stroke color, which `RichText` cannot express, so decorated
/// text is built as a `LayoutJob`.
pub(crate) fn rich_text(ui: &Ui, text: &str, style: &TextStyle) -> WidgetText {
    let rich = RichText::new(text)
        .font(style.font.font_id(ui.ctx()))
        .color(style.color);
    if style.underline.is_empty() && style.strikethrough.is_empty() {
        return rich.into();
    }
    let job = WidgetText::from(rich).into_layout_job(
        ui.style(),
        FontSelection::Default,
        ui.text_valign(),
    );
    let mut job = Arc::unwrap_or_clone(job);
    for section in &mut job.sections {
        section.format.underline = style.underline;
        section.format.strikethrough = style.strikethrough;
    }
    WidgetText::LayoutJob(Arc::new(job))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::UiTheme;

    fn theme() -> Theme {
        UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light
    }

    /// Double-clicks the text `text` draws; returns whether it reported a double click.
    fn double_clicked(text: impl Fn() -> Text) -> bool {
        let ctx = egui::Context::default();
        let (mut found, mut center) = (false, egui::Pos2::ZERO);
        let presses = [true, false, true, false];
        // A first frame to place the text, then a press and a release twice, 50 ms apart.
        for (frame, pressed) in std::iter::once(None).chain(presses.map(Some)).enumerate() {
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
                time: Some(frame as f64 * 0.05),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let response = ui.add(text());
                center = response.rect.center();
                found |= response.double_clicked();
            });
            output.textures_delta.clear();
        }
        found
    }

    #[test]
    fn sense_follows_egui_label_and_defaults_to_hover() {
        let text = || Text::new("Double-click me");
        assert_eq!(text().sense, Sense::hover());
        // Inert text reports no clicks.
        assert!(!double_clicked(|| text().selectable(false)));
        assert!(double_clicked(|| text()
            .selectable(false)
            .sense(Sense::click())));
    }

    #[test]
    fn selectable_follows_the_ui_unless_set() {
        let drags = |labels: bool, text: fn() -> Text| {
            let mut drags = false;
            let ctx = egui::Context::default();
            ctx.run_ui(Default::default(), |ui| {
                ui.style_mut().interaction.selectable_labels = labels;
                drags = ui.add(text()).sense.senses_drag();
            })
            .textures_delta
            .clear();
            drags
        };
        assert!(drags(true, || Text::new("a")));
        assert!(!drags(false, || Text::new("a")));
        assert!(drags(false, || Text::new("a").selectable(true)));
        assert!(!drags(true, || Text::new("a").selectable(false)));
    }

    #[test]
    fn the_builder_applies_a_size_over_the_variant() {
        egui::Context::default()
            .run_ui(Default::default(), |ui| {
                let theme = crate::theme::current(ui);
                let style = TextStyle::builder()
                    .variant(TextVariant::Heading)
                    .size(TextSize::Xs)
                    .build(ui);
                assert_eq!(style.font.size, theme.text_size.xs);
                assert_eq!(style.font.weight, FontWeight::Bold);
            })
            .textures_delta
            .clear();
    }

    #[test]
    fn decorations_keep_their_stroke_and_do_not_change_layout() {
        let theme = theme();
        let red = theme.colors.red.l6;
        let gray = theme.colors.gray.l6;
        let plain = TextStyle::of(&theme, TextVariant::Body);
        let decorated = TextStyle {
            underline: Stroke::new(2.0, red),
            strikethrough: Stroke::new(1.0, gray),
            ..plain.clone()
        };
        let ctx = egui::Context::default();
        let mut checks = None;
        ctx.run_ui(Default::default(), |ui| {
            // Undecorated text keeps the RichText path existing callers relied on.
            assert!(matches!(
                rich_text(ui, "Done", &plain),
                WidgetText::RichText(_)
            ));
            let galley = |style: &TextStyle| {
                rich_text(ui, "Done", style).into_galley(
                    ui,
                    None,
                    f32::INFINITY,
                    egui::TextStyle::Body,
                )
            };
            let (plain_galley, decorated_galley) = (galley(&plain), galley(&decorated));
            let format = &decorated_galley.job.sections[0].format;
            assert_eq!(format.underline, Stroke::new(2.0, red));
            assert_eq!(format.strikethrough, Stroke::new(1.0, gray));
            assert_eq!(format.color, plain.color, "text color is unchanged");
            let vertices = |g: &egui::Galley| -> usize {
                g.rows.iter().map(|r| r.visuals.mesh.vertices.len()).sum()
            };
            assert!(
                vertices(&decorated_galley) > vertices(&plain_galley),
                "lines are drawn"
            );
            let plain_rect = ui.add(Text::new("Done").style(plain.clone())).rect;
            let decorated_rect = ui.add(Text::new("Done").style(decorated.clone())).rect;
            checks = Some((plain_rect.size(), decorated_rect.size()));
        })
        .drop_without_applying_deltas();
        let (plain_size, decorated_size) = checks.unwrap();
        assert_eq!(plain_size, decorated_size);
    }
}
