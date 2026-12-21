use egui::{InnerResponse, Ui};

use crate::theme::{CardSize, Theme};

/// How a [`Card`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct CardStyle {
    /// Fill, border, corner radius and padding.
    pub frame: egui::Frame,
}
style_builder! {
    /// The theme's card at `size`: padding and corner radius grow with it.
    CardStyle => CardStyleBuilder {
        /// Which size; `CardSize::Md` unless set.
        size: CardSize = CardSize::Md,
    }
    |theme, b| CardStyle::of(theme, b.size)
}

impl CardStyle {
    pub(crate) fn of(theme: &Theme, size: CardSize) -> Self {
        Self {
            frame: super::utils::card_frame(theme, size),
        }
    }
}

/// A bordered surface around its contents, like `egui::Frame`.
///
/// ```ignore
/// Card::new().show(ui, |ui| {
///     ui.label("Inside a card");
/// });
/// ```
#[derive(Clone, Debug, Default)]
#[must_use = "show it with `.show(ui, |ui| ..)`"]
pub struct Card {
    style: Option<CardStyle>,
}
impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    /// Defaults to `CardStyle::builder().build(ui)` at [`CardSize::Md`].
    pub fn style(mut self, style: CardStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Like `egui::Frame::show`: returns the closure's value and the response for the
    /// whole card, frame included.
    pub fn show<R>(self, ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| CardStyle::builder().build(ui));
        style.frame.show(ui, add_contents)
    }
}
