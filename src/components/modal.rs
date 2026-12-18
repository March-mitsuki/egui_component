//! Items shared by the modal surfaces, [`dialog`](super::dialog) and
//! [`drawer`](super::drawer): their sections, the standard header and why a
//! close was requested.
use crate::theme::Theme;
use egui::{Context, Ui};

/// Why a modal asked to close. Close requests never change the caller's `open`
/// state; the caller accepts or vetoes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseReason {
    Escape,
    Backdrop,
    /// The close button of [`render_header`].
    CloseButton,
    /// Content called `ui.close()`, for example a Cancel button.
    Content,
}

type Slot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;
/// The sections of a dialog or drawer, all optional and rendered in a fixed
/// layout regardless of registration order: the header on top, the footer at
/// the bottom, and the body between them, which scrolls when the modal is full.
/// Each slot may be registered once; registering again replaces it.
#[derive(Default)]
pub struct Slots<'a> {
    pub(super) header: Option<Slot<'a>>,
    pub(super) body: Option<Slot<'a>>,
    pub(super) footer: Option<Slot<'a>>,
}
impl<'a> Slots<'a> {
    /// Usually [`render_header`].
    pub fn header(&mut self, render: impl FnOnce(&mut Ui) + 'a) {
        self.header = Some(Box::new(render));
    }
    pub fn body(&mut self, render: impl FnOnce(&mut Ui) + 'a) {
        self.body = Some(Box::new(render));
    }
    /// Laid out top-down; use a right-to-left layout inside for an action row.
    pub fn footer(&mut self, render: impl FnOnce(&mut Ui) + 'a) {
        self.footer = Some(Box::new(render));
    }
}

/// Options for [`render_header`].
#[derive(Clone, Copy, Debug)]
pub struct HeaderOptions<'a> {
    /// Screen-reader name of the close button, like `aria-label`. Defaults to "Close".
    pub close_aria_label: &'a str,
}
impl Default for HeaderOptions<'_> {
    fn default() -> Self {
        Self {
            close_aria_label: "Close",
        }
    }
}

/// Standard title and close button for a dialog or drawer. Returns whether the
/// close button was clicked, which the modal also reports as
/// [`CloseReason::CloseButton`]. The title also names the modal for screen readers.
pub fn render_header(ui: &mut Ui, theme: &Theme, title: &str, options: HeaderOptions<'_>) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        let title = ui.add(
            super::text::Text::new(title).style(super::text::TextStyle::of(
                theme,
                super::text::TextVariant::Heading,
            )),
        );
        super::modal_focus::label_dialog(ui.ctx(), title.id);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let style = super::icon_button::IconButtonStyle::of(
                theme,
                crate::theme::ButtonVariant::Ghost,
                None,
                crate::theme::ButtonSize::Sm,
            );
            clicked = ui
                .add(
                    super::icon_button::IconButton::new(
                        crate::icon::ICONS.close.clone(),
                        options.close_aria_label,
                    )
                    .style(style),
                )
                .clicked();
        });
    });
    if clicked {
        super::modal_focus::mark_close_button(ui.ctx());
    }
    ui.add_space(8.0);
    clicked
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
