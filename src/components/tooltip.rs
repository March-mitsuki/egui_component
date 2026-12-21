//! A themed tooltip that also shows on keyboard focus.
use egui::{InnerResponse, Response, Ui};

use crate::theme::Theme;

/// How a [`Tooltip`] looks and where it sits. Start from [`TooltipStyle::builder`].
#[derive(Clone, Debug, PartialEq)]
pub struct TooltipStyle {
    pub align: egui::RectAlign,
    pub gap: f32,
    pub frame: egui::Frame,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    TooltipStyle => TooltipStyleBuilder {
    }
    |theme, b| TooltipStyle::of(theme)
}

impl TooltipStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            align: egui::RectAlign::BOTTOM,
            gap: 6.0,
            // A small popover: callers often draw `text` in the theme's text color,
            // so the fill stays the page's background rather than inverting.
            frame: super::utils::popover_frame(theme)
                .inner_margin(egui::Margin::symmetric(10, 5))
                .corner_radius(egui::CornerRadius::same(theme.corner_radius.md as u8)),
        }
    }
}

/// Shows content while a widget is hovered or has keyboard focus (WCAG 1.4.13),
/// like [`Response::on_hover_ui`]. Escape dismisses it until the pointer leaves
/// and focus moves away.
///
/// ```ignore
/// let response = ui.add(Button::new("Save"));
/// Tooltip::new(&response).show(|ui| ui.label("Saves the draft"));
/// ```
#[must_use = "call .show(|ui| ..) to draw the tooltip"]
pub struct Tooltip<'a> {
    target: &'a Response,
    style: Option<TooltipStyle>,
    close_behavior: egui::PopupCloseBehavior,
}

impl<'a> Tooltip<'a> {
    pub fn new(target: &'a Response) -> Self {
        Self {
            target,
            style: None,
            close_behavior: egui::PopupCloseBehavior::CloseOnClick,
        }
    }

    pub fn style(mut self, style: TooltipStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// When the tooltip closes. Defaults to `CloseOnClick`.
    pub fn close_behavior(mut self, close_behavior: egui::PopupCloseBehavior) -> Self {
        self.close_behavior = close_behavior;
        self
    }

    /// Returns `None` while the tooltip is hidden.
    pub fn show<R>(self, content: impl FnOnce(&mut Ui) -> R) -> Option<InnerResponse<R>> {
        let target = self.target;
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| crate::theme::with_ctx(&target.ctx, TooltipStyle::of));
        render(target, content, &style, self.close_behavior)
    }
}

fn render<R>(
    target: &Response,
    content: impl FnOnce(&mut Ui) -> R,
    style: &TooltipStyle,
    close_behavior: egui::PopupCloseBehavior,
) -> Option<InnerResponse<R>> {
    let ctx = &target.ctx;
    let dismissed_id = target.id.with("egui_component_tooltip_dismissed");
    let hovered = target.enabled() && egui::Tooltip::should_show_tooltip(target, true);
    let focused = super::focus::keyboard_focus(target);
    let mut dismissed = ctx.data(|d| d.get_temp::<bool>(dismissed_id).unwrap_or(false));
    if !target.hovered() && !target.has_focus() {
        dismissed = false;
    }
    let mut open = (hovered || focused) && !dismissed;
    // Consume Escape only while shown, so an enclosing dialog closes on the next press.
    if open && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        dismissed = true;
        open = false;
    }
    ctx.data_mut(|d| d.insert_temp(dismissed_id, dismissed));

    let mut tooltip = egui::Tooltip::for_widget(target);
    tooltip.popup = tooltip
        .popup
        .open(open)
        .frame(style.frame)
        .align(style.align)
        .close_behavior(close_behavior)
        .gap(style.gap);
    let target_id = target.id;
    tooltip.show(|ui| {
        // Like `aria-describedby`: screen readers read the tooltip as the
        // target's description. egui gives the tooltip itself its role.
        let tooltip_id = ui.unique_id();
        ui.ctx().accesskit_node_builder(target_id, |node| {
            node.push_described_by(tooltip_id.accesskit_id());
        });
        content(ui)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{components::button, theme::UiTheme};
    use egui::{Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_focus_shows_tooltip_and_escape_dismisses_it() {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let key = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let run = |events: Vec<Event>| {
            let mut shown = false;
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let r = ui.add(button::Button::new("Save"));
                    Tooltip::new(&r)
                        .style(TooltipStyle::of(&theme))
                        .show(|_| shown = true);
                },
            )
            .textures_delta
            .clear();
            shown
        };
        assert!(!run(vec![]));
        run(vec![key(Key::Tab)]);
        assert!(run(vec![]), "shown while focused by keyboard");
        assert!(!run(vec![key(Key::Escape)]), "Escape dismisses");
        assert!(!run(vec![]), "stays dismissed while focused");
    }
}
