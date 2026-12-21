//! A keyboard-navigable menu that opens from any button.
use egui::{InnerResponse, Popup, Response, Ui};

use crate::theme::Theme;

/// How a menu's popup looks and where it sits. Start from [`MenuStyle::builder`].
/// Also used by [`IconMenuButton`](super::icon_menu_button::IconMenuButton).
#[derive(Clone, Debug, PartialEq)]
pub struct MenuStyle {
    pub align: egui::RectAlign,
    pub gap: f32,
    pub frame: egui::Frame,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    MenuStyle => MenuStyleBuilder {
    }
    |theme, b| MenuStyle::of(theme)
}

impl MenuStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            align: egui::RectAlign::BOTTOM_START,
            gap: 4.0,
            frame: super::utils::popover_frame(theme),
        }
    }
}

/// Opens a menu from a button's response, like [`Popup::menu`], with arrow-key navigation
/// and the trigger's expanded state exposed to screen readers.
///
/// ```ignore
/// let response = ui.add(Button::new("Actions"));
/// MenuButton::new(&response).show(|ui| {
///     if ui.add(Button::new("Archive")).clicked() { /* .. */ }
/// });
/// ```
#[must_use = "call .show(|ui| ..) to attach the menu"]
pub struct MenuButton<'a> {
    button: &'a Response,
    id: Option<egui::Id>,
    style: Option<MenuStyle>,
    close_behavior: egui::PopupCloseBehavior,
}

impl<'a> MenuButton<'a> {
    pub fn new(button: &'a Response) -> Self {
        Self {
            button,
            id: None,
            style: None,
            close_behavior: egui::PopupCloseBehavior::CloseOnClick,
        }
    }

    /// The popup's id, to open or close it with [`Popup::open_id`] and friends.
    /// Defaults to [`Popup::default_response_id`] of the button.
    pub fn id(mut self, id: egui::Id) -> Self {
        self.id = Some(id);
        self
    }

    pub fn style(mut self, style: MenuStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// When the menu closes. Defaults to `CloseOnClick`.
    pub fn close_behavior(mut self, close_behavior: egui::PopupCloseBehavior) -> Self {
        self.close_behavior = close_behavior;
        self
    }

    /// Returns `None` while the menu is closed.
    pub fn show<R>(self, menu: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
        let resp = self.button;
        let ctx = &resp.ctx;
        let id = self.id.unwrap_or_else(|| Popup::default_response_id(resp));
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| crate::theme::with_ctx(ctx, MenuStyle::of));
        let expanded = Popup::is_id_open(ctx, id);
        ctx.accesskit_node_builder(resp.id, |node| node.set_expanded(expanded));
        super::menu_nav::trigger(ctx, resp, id);

        let shown = Popup::menu(resp)
            .id(id)
            .frame(style.frame)
            .align(style.align)
            .close_behavior(self.close_behavior)
            .gap(style.gap)
            .show(|ui| super::menu_nav::content(ui, resp, id, menu));
        super::menu_nav::after(ctx, resp, id);
        shown
    }
}
