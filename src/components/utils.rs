use egui::{Color32, CornerRadius, Frame, Margin, Shadow, Stroke, Ui};

use crate::theme::{CardSize, Theme};

/// The theme's card frame for `size`; cards, dialogs and windows start from it.
pub(crate) fn card_frame(theme: &Theme, size: CardSize) -> Frame {
    let margin = match size {
        CardSize::Sm => Margin::same(12),
        CardSize::Md => Margin::same(16),
        CardSize::Lg => Margin::same(24),
    };
    let corner_radius = match size {
        CardSize::Sm => CornerRadius::same(theme.corner_radius.lg as u8),
        CardSize::Md => CornerRadius::same(theme.corner_radius.xl as u8),
        CardSize::Lg => CornerRadius::same(theme.corner_radius.xl as u8),
    };
    Frame::new()
        .inner_margin(margin)
        .outer_margin(Margin::same(0))
        .corner_radius(corner_radius)
        // A quiet border and no shadow, like shadcn/ui's card.
        .fill(theme.colors.bg.base)
        .stroke(Stroke::new(1.0_f32, surface_border(theme)))
}

// Shared defaults, after shadcn/ui's "nova" style: quiet borders, muted fills and
// rounded popovers. Components read these so their defaults agree.

/// The border of surfaces such as cards, popovers and separators.
pub(crate) fn surface_border(theme: &Theme) -> Color32 {
    theme.colors.gray.l1
}

/// The border of controls such as inputs, outline buttons and checkboxes: a step
/// stronger than [`surface_border`].
pub(crate) fn control_border(theme: &Theme) -> Color32 {
    theme.colors.gray.l2
}

/// Secondary text: descriptions, placeholders, icons beside a value.
pub(crate) fn muted_text(theme: &Theme) -> Color32 {
    theme.colors.gray.l6
}

/// The close button of dialogs, drawers and windows, so they all have the same one: a
/// small button with a medium one's icon, since a small icon looks cramped in it.
pub(super) fn close_button(theme: &Theme) -> super::icon_button::IconButtonStyle {
    super::icon_button::IconButtonStyle {
        icon_size: theme.button.md.icon_size,
        ..super::icon_button::IconButtonStyle::of(
            theme,
            crate::theme::ButtonVariant::Ghost,
            None,
            crate::theme::ButtonSize::Sm,
        )
    }
}

/// The deeper shadow under dialogs and drawers.
pub(crate) fn dialog_shadow() -> Shadow {
    Shadow {
        offset: [0, 8],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(40),
    }
}

/// The soft shadow under popovers and menus.
pub(crate) fn popover_shadow() -> Shadow {
    Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_black_alpha(28),
    }
}

/// The frame of a popover, a select's list or a menu: the page's background, a
/// quiet border, `lg` corners and 4 points of padding.
pub(crate) fn popover_frame(theme: &Theme) -> Frame {
    Frame::new()
        .fill(theme.colors.bg.base)
        .stroke(Stroke::new(1.0_f32, surface_border(theme)))
        .corner_radius(CornerRadius::same(theme.corner_radius.lg as u8))
        .inner_margin(Margin::same(4))
        .shadow(popover_shadow())
}

/// The accessibility node of the nearest area around `ui` of one of `kinds`,
/// such as the `Modal` of a dialog or the `Menu` of a popup, or `ui`'s own node
/// outside one. egui already gives that node a role from its kind, so a
/// component sets its role and name there instead of adding a second node of
/// the same role inside it.
pub(crate) fn area_node(ui: &Ui, kinds: &[egui::UiKind]) -> egui::Id {
    ui.stack()
        .iter()
        .find(|frame| frame.kind().is_some_and(|kind| kinds.contains(&kind)))
        .map_or_else(|| ui.unique_id(), |frame| frame.unique_id)
}
