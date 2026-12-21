//! Items shared by the modal surfaces, [`dialog`](super::dialog) and
//! [`drawer`](super::drawer): the standard header's look, what they return and why a
//! close was requested.
use crate::theme::Theme;
use egui::{Context, Ui};

/// Why a modal asked to close.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseReason {
    Escape,
    Backdrop,
    /// The close button of the standard header (`.title(..)`).
    CloseButton,
    /// Content called `ui.close()`, for example a Cancel button.
    Content,
}

pub(super) type Slot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// How the standard header of a [`Dialog`](super::dialog::Dialog) or
/// [`Drawer`](super::drawer::Drawer) looks: its title and close button.
#[derive(Clone, Debug, PartialEq)]
pub struct ModalHeaderStyle {
    pub title: super::text::TextStyle,
    pub close_button: super::icon_button::IconButtonStyle,
    /// Space between the header and the body.
    pub item_spacing: f32,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    ModalHeaderStyle => ModalHeaderStyleBuilder {
    }
    |theme, b| ModalHeaderStyle::of(theme)
}

impl ModalHeaderStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            title: super::text::TextStyle::of(theme, super::text::TextVariant::Heading),
            close_button: super::icon_button::IconButtonStyle::of(
                theme,
                crate::theme::ButtonVariant::Ghost,
                None,
                crate::theme::ButtonSize::Sm,
            ),
            item_spacing: 8.0,
        }
    }
}

/// What a shown [`Dialog`](super::dialog::Dialog) or [`Drawer`](super::drawer::Drawer)
/// returns.
pub struct ModalResponse<R> {
    /// What the body returned.
    pub inner: R,
    pub response: egui::Response,
    /// Why it asked to close this frame, if it did. With `.open(&mut open)` set,
    /// `open` is already false; set it back to true to keep it open.
    pub close_reason: Option<CloseReason>,
}

/// The settings that dialogs and drawers share.
pub(super) struct Parts<'a> {
    pub(super) open: Option<&'a mut bool>,
    pub(super) title: Option<String>,
    pub(super) close_aria_label: String,
    pub(super) aria_label: Option<String>,
    pub(super) header: Option<Slot<'a>>,
    pub(super) footer: Option<Slot<'a>>,
    pub(super) close_on_escape: bool,
    pub(super) close_on_backdrop: bool,
}

impl Default for Parts<'_> {
    fn default() -> Self {
        Self {
            open: None,
            title: None,
            close_aria_label: "Close".to_owned(),
            aria_label: None,
            header: None,
            footer: None,
            close_on_escape: true,
            close_on_backdrop: true,
        }
    }
}

impl<'a> Parts<'a> {
    /// The header to draw: the standard one for a title, or the caller's own.
    pub(super) fn take_header(&mut self, style: ModalHeaderStyle) -> Option<Slot<'a>> {
        match self.title.take() {
            Some(title) => {
                let label = std::mem::take(&mut self.close_aria_label);
                Some(Box::new(move |ui: &mut Ui| {
                    header(ui, &style, &title, &label);
                }))
            }
            None => self.header.take(),
        }
    }

    /// Applies a close request to `open`.
    pub(super) fn close(&mut self, reason: Option<CloseReason>) {
        if reason.is_some()
            && let Some(open) = self.open.as_deref_mut()
        {
            *open = false;
        }
    }
}

/// The builder methods that [`Dialog`](super::dialog::Dialog) and
/// [`Drawer`](super::drawer::Drawer) share; they keep them in `self.parts`.
macro_rules! modal_methods {
    ($lt:lifetime) => {
        /// Shows it while `open` is true, and sets `open` to false on a close request:
        /// Escape, a backdrop click, the header's close button or `ui.close()` in the
        /// content. Without it, it is always shown and only reports close requests.
        pub fn open(mut self, open: &$lt mut bool) -> Self {
            self.parts.open = Some(open);
            self
        }

        /// Draws the standard header: this title and a close button. The title also
        /// names it for screen readers (like `aria-labelledby`). Replaces
        /// [`Self::header`].
        pub fn title(mut self, title: impl Into<String>) -> Self {
            self.parts.title = Some(title.into());
            self
        }

        /// Screen-reader name of the header's close button. Defaults to "Close".
        pub fn close_aria_label(mut self, label: impl Into<String>) -> Self {
            self.parts.close_aria_label = label.into();
            self
        }

        /// Screen-reader name, like `aria-label`. Needed without [`Self::title`].
        pub fn aria_label(mut self, label: impl Into<String>) -> Self {
            self.parts.aria_label = Some(label.into());
            self
        }

        /// Your own header, drawn above the body, for when [`Self::title`] is not enough.
        pub fn header(mut self, header: impl FnOnce(&mut egui::Ui) + $lt) -> Self {
            self.parts.header = Some(Box::new(header));
            self
        }

        /// Drawn below the body, which scrolls between header and footer. Laid out
        /// top-down; use a right-to-left layout inside for an action row.
        pub fn footer(mut self, footer: impl FnOnce(&mut egui::Ui) + $lt) -> Self {
            self.parts.footer = Some(Box::new(footer));
            self
        }

        /// Whether Escape asks to close it. Defaults to `true`.
        pub fn close_on_escape(mut self, close_on_escape: bool) -> Self {
            self.parts.close_on_escape = close_on_escape;
            self
        }

        /// Whether a click on the backdrop asks to close it. Defaults to `true`.
        pub fn close_on_backdrop(mut self, close_on_backdrop: bool) -> Self {
            self.parts.close_on_backdrop = close_on_backdrop;
            self
        }
    };
}
pub(super) use modal_methods;

/// The standard title and close button. A click on the close button is reported as
/// [`CloseReason::CloseButton`].
fn header(ui: &mut Ui, style: &ModalHeaderStyle, title: &str, close_aria_label: &str) {
    let mut clicked = false;
    ui.horizontal(|ui| {
        let title = ui.add(super::text::Text::new(title).style(style.title.clone()));
        super::modal_focus::label_dialog(ui.ctx(), title.id);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            clicked = ui
                .add(
                    super::icon_button::IconButton::new(
                        crate::icon::ICONS.close.clone(),
                        close_aria_label,
                    )
                    .style(style.close_button.clone()),
                )
                .clicked();
        });
    });
    if clicked {
        super::modal_focus::mark_close_button(ui.ctx());
    }
    ui.add_space(style.item_spacing);
}

/// The close request of a shown modal, in priority order.
pub(super) fn close_reason<R>(
    ctx: &Context,
    modal: &egui::ModalResponse<R>,
    close_button: bool,
    close_on_escape: bool,
    close_on_backdrop: bool,
) -> Option<CloseReason> {
    if !modal.is_top_modal {
        None
    } else if close_button {
        Some(CloseReason::CloseButton)
    } else if modal.response.should_close() {
        Some(CloseReason::Content)
    } else if close_on_backdrop && modal.backdrop_response.clicked() {
        Some(CloseReason::Backdrop)
    } else if close_on_escape
        && !modal.any_popup_open
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    {
        Some(CloseReason::Escape)
    } else {
        None
    }
}
