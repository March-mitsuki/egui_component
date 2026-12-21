//! A split button: a main icon action plus a handle that opens a menu of more icon actions.
use egui::{
    Color32, Image, InnerResponse, Popup, Rect, Rgba, Role, Sense, StrokeKind, Ui, WidgetInfo, vec2,
};

use super::focus;
use super::menu_button::MenuStyle;
use crate::components::{icon_button, text, tooltip};
use crate::icon::ICONS;
use crate::theme::Theme;

/// How an [`IconMenuButton`] looks. Start from [`IconMenuButtonStyle::builder`].
#[derive(Clone, Debug, PartialEq)]
pub struct IconMenuButtonStyle {
    /// The main action, and each action in the menu.
    pub button: icon_button::IconButtonStyle,
    pub menu: MenuStyle,
    pub tooltip: tooltip::TooltipStyle,
    pub item_spacing: f32,
    pub menu_handle_width: f32,
    pub menu_handle_icon_size: f32,
}

style_builder! {
    /// The look of the theme set with [`crate::set_theme`], for the current light or dark mode.
    IconMenuButtonStyle => IconMenuButtonStyleBuilder {
    }
    |theme, b| IconMenuButtonStyle::of(theme)
}

impl IconMenuButtonStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            button: icon_button::IconButtonStyle::of(
                theme,
                crate::theme::ButtonVariant::Ghost,
                None,
                crate::theme::ButtonSize::Lg,
            ),
            menu: MenuStyle::of(theme),
            tooltip: tooltip::TooltipStyle::of(theme),
            item_spacing: 0.0,
            menu_handle_width: 12.0,
            menu_handle_icon_size: 12.0,
        }
    }
}

/// One action of an [`IconMenuButton`]: its icon, and the text of its tooltip and
/// accessible name.
pub struct IconWithTooltip<'a> {
    pub icon: egui::ImageSource<'a>,
    pub tooltip: String,
}

impl<'a> IconWithTooltip<'a> {
    pub fn new(icon: impl Into<egui::ImageSource<'a>>, tooltip: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            tooltip: tooltip.into(),
        }
    }
}

/// The first icon is the main action; the rest open from the menu handle.
///
/// ```ignore
/// let clicked = IconMenuButton::new([
///     IconWithTooltip::new(ICONS.copy.clone(), "Copy"),
///     IconWithTooltip::new(ICONS.share.clone(), "Share"),
/// ])
/// .show(ui)
/// .inner; // Some(index) of the action clicked this frame
/// ```
#[must_use = "call .show(ui) to draw the button"]
pub struct IconMenuButton<'a> {
    icons: Vec<IconWithTooltip<'a>>,
    id_salt: Option<egui::IdSalt>,
    style: Option<IconMenuButtonStyle>,
    menu_handle_aria_label: String,
    close_behavior: egui::PopupCloseBehavior,
}

impl<'a> IconMenuButton<'a> {
    pub fn new(icons: impl IntoIterator<Item = IconWithTooltip<'a>>) -> Self {
        Self {
            icons: icons.into_iter().collect(),
            id_salt: None,
            style: None,
            menu_handle_aria_label: "More options".to_owned(),
            close_behavior: egui::PopupCloseBehavior::CloseOnClick,
        }
    }

    /// Names the menu, to find it with [`Self::popup_id`].
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = Some(egui::IdSalt::new(id_salt));
        self
    }

    pub fn style(mut self, style: IconMenuButtonStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Accessible name of the menu handle. Defaults to "More options".
    pub fn menu_handle_aria_label(mut self, label: impl Into<String>) -> Self {
        self.menu_handle_aria_label = label.into();
        self
    }

    /// When the menu closes. Defaults to `CloseOnClick`.
    pub fn close_behavior(mut self, close_behavior: egui::PopupCloseBehavior) -> Self {
        self.close_behavior = close_behavior;
        self
    }

    /// The id of the menu of a button given [`Self::id_salt`] in this `ui`.
    pub fn popup_id(ui: &Ui, id_salt: impl egui::AsIdSalt) -> egui::Id {
        ui.make_persistent_id(egui::IdSalt::new(id_salt))
    }

    /// The response is the main action's. `inner` is the index of the icon clicked this
    /// frame, if any.
    pub fn show(self, ui: &mut Ui) -> InnerResponse<Option<usize>> {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| IconMenuButtonStyle::builder().build(ui));
        let id = self.id_salt.map(|salt| ui.make_persistent_id(salt));
        render(
            ui,
            id,
            self.icons,
            style,
            &self.menu_handle_aria_label,
            self.close_behavior,
        )
    }
}

fn render(
    ui: &mut Ui,
    id: Option<egui::Id>,
    icons: Vec<IconWithTooltip<'_>>,
    style: IconMenuButtonStyle,
    menu_handle_aria_label: &str,
    close_behavior: egui::PopupCloseBehavior,
) -> InnerResponse<Option<usize>> {
    let mut clicked = None;
    let total_width = style.button.width + style.item_spacing + style.menu_handle_width;
    let size = vec2(total_width, style.button.height);

    // 1. Allocate space for the entire component
    let (rect, layout) = ui.allocate_exact_size(size, Sense::hover());

    // 2. Define sub-rectangles for label and menu handle
    let label_rect = Rect::from_min_size(rect.min, vec2(style.button.width, style.button.height));
    let menu_handle_rect = Rect::from_min_size(
        rect.min + vec2(style.button.width + style.item_spacing, 0.0),
        vec2(style.menu_handle_width, style.button.height),
    );

    // 3. Interactions
    let response = ui.interact(label_rect, layout.id.with("main_action"), Sense::click());
    let menu_handle_response = ui.interact(
        menu_handle_rect,
        layout.id.with("menu_handle"),
        Sense::click(),
    );

    // 4. Hover logic and animations
    // Combine hover states so that hovering the handle also triggers the overall background effect
    let is_hovered = response.hovered() || menu_handle_response.hovered();
    let bg_animation = ui
        .ctx()
        .animate_bool_with_time(response.id, is_hovered, 0.2);

    let menu_handle_hovered = menu_handle_response.hovered();
    let menu_icon_animation =
        ui.ctx()
            .animate_bool_with_time(response.id.with("menu_icon"), menu_handle_hovered, 0.15);

    // 5. Background color calculation
    let is_active =
        response.is_pointer_button_down_on() || menu_handle_response.is_pointer_button_down_on();
    let fill_color = if is_active {
        style.button.palette.active_fill
    } else {
        let base_rgba = Rgba::from(style.button.palette.fill);
        let hover_rgba = Rgba::from(style.button.palette.hover_fill);
        let mixed_rgba = base_rgba * (1.0 - bg_animation) + hover_rgba * bg_animation;
        Color32::from(mixed_rgba)
    };

    // 6. Draw the common background
    ui.painter().rect(
        rect,
        style.button.corner_radius,
        fill_color,
        style.button.palette.stroke,
        StrokeKind::Inside,
    );

    // 7. Draw label icon
    if let Some(icon_with_tooltip) = icons.first() {
        let icon_size = vec2(style.button.icon_size, style.button.icon_size);
        let icon_rect = Rect::from_center_size(label_rect.center(), icon_size);
        Image::new(icon_with_tooltip.icon.clone())
            .tint(style.button.palette.text_color)
            .paint_at(ui, icon_rect);

        tooltip::Tooltip::new(&response)
            .style(style.tooltip.clone())
            .show(|ui| {
                ui.add(text::Text::new(&icon_with_tooltip.tooltip));
            });
    }

    // 8. Draw menu handle icon (arrow_down) with positional offset on hover
    let menu_icon_size = vec2(style.menu_handle_icon_size, style.menu_handle_icon_size);
    let arrow_offset = menu_icon_animation * 4.0;
    let menu_icon_rect = Rect::from_center_size(
        menu_handle_rect.center() + vec2(0.0, arrow_offset),
        menu_icon_size,
    );
    Image::new(ICONS.arrow_down.clone())
        .tint(style.button.palette.text_color)
        .paint_at(ui, menu_icon_rect);

    for part in [&response, &menu_handle_response] {
        focus::ring(
            ui,
            part,
            part.rect,
            style.button.corner_radius,
            style.button.focus_ring,
        );
    }

    // The main action has its own hit area, so keyboard and pointer clicks share one path.
    if response.clicked() {
        clicked = Some(0);
    }

    // 10. Popup Menu logic
    // The menu_handle_response created earlier is used to trigger the popup
    let main_label = icons.first().map_or("", |icon| icon.tooltip.as_str());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), main_label));
    menu_handle_response
        .widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), menu_handle_aria_label));
    let id = id.unwrap_or_else(|| Popup::default_response_id(&menu_handle_response));
    let expanded = Popup::is_id_open(ui.ctx(), id);
    ui.ctx()
        .accesskit_node_builder(menu_handle_response.id, |node| {
            node.set_expanded(expanded);
        });
    super::menu_nav::trigger(ui.ctx(), &menu_handle_response, id);
    Popup::menu(&menu_handle_response)
        .id(id)
        .frame(style.menu.frame)
        .align(style.menu.align)
        .close_behavior(close_behavior)
        .gap(style.menu.gap)
        .show(|ui| {
            super::menu_nav::content(ui, &menu_handle_response, id, |ui| {
                for (index, icon_with_tooltip) in icons.iter().skip(1).enumerate() {
                    let btn_resp = ui.add(
                        icon_button::IconButton::new(
                            icon_with_tooltip.icon.clone(),
                            icon_with_tooltip.tooltip.as_str(),
                        )
                        .style(style.button.clone()),
                    );
                    tooltip::Tooltip::new(&btn_resp)
                        .style(style.tooltip.clone())
                        .show(|ui| {
                            ui.add(text::Text::new(&icon_with_tooltip.tooltip));
                        });
                    if btn_resp.clicked() {
                        clicked = Some(index + 1);
                    }
                }
            })
        });
    super::menu_nav::after(ui.ctx(), &menu_handle_response, id);

    // Ensure the pointing hand cursor appears for both the component and its handle
    menu_handle_response.on_hover_cursor(egui::CursorIcon::PointingHand);
    InnerResponse::new(
        clicked,
        response.on_hover_cursor(egui::CursorIcon::PointingHand),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_activates_each_part_independently() {
        let ctx = Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap()
                .light;
        let mut id = egui::Id::NULL;
        let mut clicks = Vec::new();
        let mut run = |key: Option<Key>| {
            let events = key
                .into_iter()
                .map(|key| Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                })
                .collect();
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let shown = IconMenuButton::new([
                        IconWithTooltip::new(ICONS.arrow_down.clone(), "Main"),
                        IconWithTooltip::new(ICONS.close.clone(), "Option"),
                    ])
                    .id_salt("split")
                    .style(IconMenuButtonStyle::of(&theme))
                    .show(ui);
                    clicks.extend(shown.inner);
                    id = IconMenuButton::popup_id(ui, "split");
                },
            )
            .textures_delta
            .clear();
            (clicks.clone(), Popup::is_id_open(&ctx, id))
        };

        run(None);
        assert_eq!(run(Some(Key::Tab)), (vec![], false));
        assert_eq!(run(Some(Key::Enter)), (vec![0], false));
        assert_eq!(run(Some(Key::Tab)), (vec![0], false));
        assert_eq!(run(Some(Key::Space)), (vec![0], true));
    }
}
