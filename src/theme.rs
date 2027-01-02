use std::sync::{Arc, LazyLock};

use egui::{Color32, Stroke, Ui};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AvatarSize {
    Sm,
    Md,
    Lg,
}

/// The theme's text sizes by name; [`TextSizeTokens`] holds their points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextSize {
    Xxs,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Xs,
    Sm,
    Md,
    Lg,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Solid,
    Surface,
    Outline,
    Ghost,
}
/// The colors of a [`Button`](crate::components::button::Button). Only the
/// background changes with hover and press; the text and border stay the same.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonPalette {
    pub fill: Color32,
    pub hover_fill: Color32,
    pub active_fill: Color32,
    pub text_color: Color32,
    pub stroke: Stroke,
}

impl ButtonPalette {
    /// The colors of a `variant` button in `color`; `None` uses the foreground color.
    pub(crate) fn of(theme: &Theme, variant: ButtonVariant, color: Option<Color>) -> Self {
        match color {
            Some(color) => color.to_button_palette(variant),
            None => match variant {
                ButtonVariant::Solid => Self {
                    fill: theme.colors.fg.base,
                    hover_fill: theme.colors.fg.base.gamma_multiply(0.8),
                    active_fill: theme.colors.fg.base.gamma_multiply(0.7),
                    text_color: theme.colors.bg.base,
                    stroke: Stroke::NONE,
                },
                // A muted gray fill with foreground text, like shadcn/ui's secondary
                // button, in the gray of an avatar's fallback circle.
                ButtonVariant::Surface => Self {
                    fill: theme.colors.gray.l1,
                    hover_fill: theme.colors.gray.l2,
                    active_fill: theme.colors.gray.l3,
                    text_color: theme.colors.fg.base,
                    stroke: Stroke::NONE,
                },
                // The page's background inside a quiet border, muted on hover.
                ButtonVariant::Outline => Self {
                    fill: theme.colors.bg.base,
                    hover_fill: theme.colors.gray.l0,
                    active_fill: theme.colors.gray.l1,
                    text_color: theme.colors.fg.base,
                    stroke: Stroke::new(1.0_f32, theme.colors.gray.l2),
                },
                // Hovered, the same gray as a surface button.
                ButtonVariant::Ghost => Self {
                    fill: Color32::TRANSPARENT,
                    hover_fill: theme.colors.gray.l1,
                    active_fill: theme.colors.gray.l2,
                    text_color: theme.colors.fg.base,
                    stroke: Stroke::NONE,
                },
            },
        }
    }
}

/// The sizes of a [`Button`](crate::components::button::Button).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonMetrics {
    /// Height of the button, or more when the content and `inner_margin` need it.
    pub min_height: f32,
    /// Space between the edge and the content. Left and right space the content from
    /// the sides; top and bottom count only when they make the button taller than
    /// `min_height`.
    pub inner_margin: egui::Margin,
    pub icon_size: f32,
    pub corner_radius: egui::CornerRadius,
    /// Space between an icon and the text.
    pub icon_spacing: f32,
}

impl ButtonMetrics {
    /// The sizes of a `size` button. Its text size is in the button style's `font`.
    pub(crate) fn of(theme: &Theme, size: ButtonSize) -> Self {
        let style = theme.button.get(size);
        let radius = match size {
            ButtonSize::Xs | ButtonSize::Sm => theme.corner_radius.md,
            ButtonSize::Md | ButtonSize::Lg => theme.corner_radius.lg,
        };
        Self {
            min_height: style.min_height,
            inner_margin: style.inner_margin,
            icon_size: style.icon_size,
            corner_radius: egui::CornerRadius::same(radius as u8),
            icon_spacing: style.icon_spacing,
        }
    }
}

/// How a [`badge`](crate::components::badge) is filled. Badges are not
/// interactive, so unlike [`ButtonVariant`] there is no ghost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeVariant {
    Solid,
    Surface,
    Outline,
}
/// Colors of a [`badge`](crate::components::badge); it has no hover or pressed state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BadgePalette {
    pub fill: Color32,
    pub text_color: Color32,
    pub stroke: Stroke,
}

/// Sizes of a [`select`](crate::components::select) trigger, matching the button of
/// the same size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectSize {
    Xs,
    Sm,
    #[default]
    Md,
    Lg,
}
/// Sizes of a [`checkbox`](crate::components::checkbox).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CheckboxSize {
    Sm,
    #[default]
    Md,
    Lg,
}
/// Sizes of a [`switch`](crate::components::switch).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchSize {
    Sm,
    #[default]
    Md,
    Lg,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEditSize {
    Xs,
    Sm,
    Md,
    Lg,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextEditVariant {
    Subtle,
    Outline,
    Flushed,
}
/// Colors of an input-like control: [`text_edit`](crate::components::text_edit)
/// and the [`select`](crate::components::select) trigger. "Focus" also covers an
/// open select popup. Disabled colors are derived by fading, as in other components.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputPalette {
    pub fill: Color32,
    pub hover_fill: Color32,
    pub focus_fill: Color32,
    pub text_color: Color32,
    pub hint_text_color: Color32,
    pub stroke: Stroke,
    pub hover_stroke: Stroke,
    pub focus_stroke: Stroke,
    /// Border while the value is invalid, e.g. after failed validation; the
    /// focused border keeps `focus_stroke`'s width.
    pub invalid_stroke: Stroke,
}
impl InputPalette {
    /// The border while not focused: `invalid_stroke` while invalid, which hover
    /// leaves unchanged, otherwise `border_stroke` blended toward `hover_stroke`
    /// by `hover` (0..=1).
    pub fn border(&self, hover: f32, invalid: bool) -> Stroke {
        if invalid {
            return self.invalid_stroke;
        }
        let (a, b) = (self.stroke, self.hover_stroke);
        Stroke::new(
            egui::lerp(a.width..=b.width, hover),
            Color32::from(
                egui::Rgba::from(a.color) * (1.0 - hover) + egui::Rgba::from(b.color) * hover,
            ),
        )
    }

    /// The border while focused: `focus_stroke`, in `invalid_stroke`'s color
    /// while invalid.
    pub fn focus(&self, invalid: bool) -> Stroke {
        if invalid {
            Stroke::new(self.focus_stroke.width, self.invalid_stroke.color)
        } else {
            self.focus_stroke
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSize {
    Sm,
    Md,
    Lg,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
pub struct Color {
    /// Text/icon color on solid surfaces (`l5`/`l6`/`l7`), e.g. solid button
    /// text and the switch knob. Keep at least 4.5:1 contrast with them.
    pub foreground: Color32,
    pub l0: Color32,
    pub l1: Color32,
    pub l2: Color32,
    pub l3: Color32,
    pub l4: Color32,
    pub l5: Color32,
    pub l6: Color32,
    pub l7: Color32,
    pub l8: Color32,
    pub l9: Color32,
}
impl Color {
    pub fn normal(&self) -> Color32 {
        self.l6
    }

    pub fn hover(&self) -> Color32 {
        self.l5
    }

    pub fn active(&self) -> Color32 {
        self.l7
    }

    pub fn border(&self) -> Color32 {
        self.l2
    }

    /// A badge in this scale, colored like a button of the same variant.
    pub fn to_badge_palette(self, variant: BadgeVariant) -> BadgePalette {
        match variant {
            BadgeVariant::Solid => BadgePalette {
                fill: self.normal(),
                text_color: self.foreground,
                stroke: Stroke::NONE,
            },
            BadgeVariant::Surface => BadgePalette {
                fill: self.l0,
                text_color: self.normal(),
                stroke: Stroke::NONE,
            },
            BadgeVariant::Outline => BadgePalette {
                fill: Color32::TRANSPARENT,
                text_color: self.normal(),
                stroke: Stroke::new(1.0_f32, self.normal()),
            },
        }
    }

    pub fn to_button_palette(self, variant: ButtonVariant) -> ButtonPalette {
        match variant {
            ButtonVariant::Solid => ButtonPalette {
                fill: self.normal(),
                text_color: self.foreground,
                hover_fill: self.hover(),
                active_fill: self.active(),
                stroke: Stroke::NONE,
            },
            ButtonVariant::Surface => ButtonPalette {
                fill: self.l0,
                text_color: self.normal(),
                hover_fill: self.l1,
                active_fill: self.l2,
                stroke: Stroke::NONE,
            },
            ButtonVariant::Outline => ButtonPalette {
                fill: Color32::TRANSPARENT,
                text_color: self.normal(),
                hover_fill: self.l0,
                active_fill: self.l1,
                stroke: Stroke::new(1.0_f32, self.normal()),
            },
            ButtonVariant::Ghost => ButtonPalette {
                fill: Color32::TRANSPARENT,
                text_color: self.normal(),
                hover_fill: self.l0,
                active_fill: self.l1,
                stroke: Stroke::NONE,
            },
        }
    }
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct SetColor {
    pub base: Color32,
    /// 一般来说比 base 深一点
    pub subtle: Color32,
    /// 一般来说比 base 浅一点
    pub accent: Color32,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Colors {
    pub bg: SetColor,
    pub fg: SetColor,
    pub primary: Color,
    pub gray: Color,
    pub red: Color,
    pub green: Color,
    pub blue: Color,
    pub yellow: Color,
    pub orange: Color,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct CornerRadius {
    pub xxs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct TextSizeTokens {
    pub xxs: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub xl: f32,
}

impl TextSizeTokens {
    /// The points of `size`.
    pub(crate) fn get(&self, size: TextSize) -> f32 {
        match size {
            TextSize::Xxs => self.xxs,
            TextSize::Xs => self.xs,
            TextSize::Sm => self.sm,
            TextSize::Md => self.md,
            TextSize::Lg => self.lg,
            TextSize::Xl => self.xl,
        }
    }
}

/// The theme's sizes for a button of one size, which [`ButtonMetrics`] and the
/// controls as tall as a button (select, text edit, icon button) start from.
#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct ButtonToken {
    /// A button's height; an icon button's width and height.
    pub min_height: f32,
    /// Space between a button's edge and its content.
    pub inner_margin: egui::Margin,
    pub text_size: f32,
    pub icon_size: f32,
    /// Space between an icon and the text.
    pub icon_spacing: f32,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct ButtonTokens {
    pub xs: ButtonToken,
    pub sm: ButtonToken,
    pub md: ButtonToken,
    pub lg: ButtonToken,
}

impl ButtonTokens {
    /// The sizes of a `size` button.
    pub(crate) fn get(&self, size: ButtonSize) -> ButtonToken {
        match size {
            ButtonSize::Xs => self.xs,
            ButtonSize::Sm => self.sm,
            ButtonSize::Md => self.md,
            ButtonSize::Lg => self.lg,
        }
    }
}

/// The theme's size for an avatar of one size.
#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct AvatarToken {
    pub size: f32,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct AvatarTokens {
    pub sm: AvatarToken,
    pub md: AvatarToken,
    pub lg: AvatarToken,
}

/// The shadows under what floats over the page.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct ShadowTokens {
    /// The soft shadow under popovers, menus, tooltips and toasts.
    pub popover: egui::Shadow,
    /// The deeper shadow under dialogs, drawers and windows.
    pub dialog: egui::Shadow,
}

/// The keyboard focus indicator shared by all components.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
pub struct FocusRing {
    /// Keep at least 3:1 contrast with the surfaces it is drawn on (WCAG 1.4.11).
    pub color: Color32,
    /// Stroke width in points; WCAG 2.4.13 suggests at least 2.
    pub width: f32,
}

impl FocusRing {
    pub fn stroke(self) -> Stroke {
        Stroke::new(self.width, self.color)
    }

    /// Black or white, whichever contrasts more with the ring. Drawn between
    /// the ring and the control's fill so the ring is visible on any fill.
    pub fn separator_color(self) -> Color32 {
        let contrast = |c| crate::theme_gen::contrast_ratio(self.color, c);
        if contrast(Color32::WHITE) >= contrast(Color32::BLACK) {
            Color32::WHITE
        } else {
            Color32::BLACK
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Theme {
    pub colors: Colors,
    pub focus_ring: FocusRing,
    pub corner_radius: CornerRadius,
    pub shadow: ShadowTokens,
    pub text_size: TextSizeTokens,
    pub avatar: AvatarTokens,
    pub button: ButtonTokens,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct UiTheme {
    pub dark: Theme,
    pub light: Theme,
}

impl UiTheme {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_json(path: impl AsRef<std::path::Path>) -> anyhow::Result<Self> {
        let json = std::fs::read_to_string(path)?;
        serde_json::from_str(&json).map_err(anyhow::Error::from)
    }

    pub fn from_json_bytes(bytes: &[u8]) -> anyhow::Result<Self> {
        serde_json::from_slice(bytes).map_err(anyhow::Error::from)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap()
    }
}

fn theme_id() -> egui::Id {
    egui::Id::unique("egui_component/theme")
}

/// The theme used until [`set_theme`](crate::set_theme) is called:
/// `examples/theme.json`.
static DEFAULT_THEME: LazyLock<Arc<UiTheme>> = LazyLock::new(|| {
    Arc::new(
        UiTheme::from_json_bytes(include_bytes!("../examples/theme.json"))
            .expect("the bundled theme.json is valid"),
    )
});

pub(crate) fn store(ctx: &egui::Context, theme: UiTheme) {
    ctx.data_mut(|data| data.insert_temp(theme_id(), Arc::new(theme)));
}

/// The theme `ui` draws with: the one set with [`set_theme`](crate::set_theme), dark when
/// `ui`'s visuals are. For a style of your own built from the theme, as this crate's
/// `XStyle::builder()` are.
pub fn current(ui: &Ui) -> Theme {
    with_current(ui, Theme::clone)
}

/// Calls `f` with the theme in `ui`'s context, dark when `ui`'s visuals are.
pub(crate) fn with_current<R>(ui: &Ui, f: impl FnOnce(&Theme) -> R) -> R {
    with_mode(ui.ctx(), ui.visuals().dark_mode, f)
}

/// [`with_current`] for code with only a context, such as a tooltip on a response:
/// dark when the context's global style is.
pub(crate) fn with_ctx<R>(ctx: &egui::Context, f: impl FnOnce(&Theme) -> R) -> R {
    with_mode(ctx, ctx.global_style().visuals.dark_mode, f)
}

fn with_mode<R>(ctx: &egui::Context, dark: bool, f: impl FnOnce(&Theme) -> R) -> R {
    let ui_theme = ctx
        .data(|data| data.get_temp::<Arc<UiTheme>>(theme_id()))
        .unwrap_or_else(|| DEFAULT_THEME.clone());
    if dark {
        f(&ui_theme.dark)
    } else {
        f(&ui_theme.light)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn brand_theme() -> UiTheme {
        UiTheme::from_json_bytes(include_bytes!("../examples/theme.json")).unwrap()
    }
    #[test]
    fn brand_colors_and_solid_foregrounds_follow_each_mode() {
        let ui = brand_theme();
        for (theme, primary, bg, fg, on_primary) in [
            (&ui.light, "#584EDC", "#FDFDFD", "#141414", "#FFFFFF"),
            (&ui.dark, "#A1A8FF", "#0D0D0D", "#F2F2F2", "#000000"),
        ] {
            assert_eq!(
                theme.colors.primary.normal(),
                Color32::from_hex(primary).unwrap()
            );
            assert_eq!(theme.colors.bg.base, Color32::from_hex(bg).unwrap());
            assert_eq!(theme.colors.fg.base, Color32::from_hex(fg).unwrap());
            let palette = theme.colors.primary.to_button_palette(ButtonVariant::Solid);
            assert_eq!(palette.text_color, Color32::from_hex(on_primary).unwrap());
            assert_eq!(
                crate::components::switch::SwitchStyle::of(theme, SwitchSize::Md, None).knob_color,
                palette.text_color
            );
        }
    }
    #[test]
    fn theme_json_requires_foreground_focus_ring_and_shadow() {
        let theme = serde_json::to_value(brand_theme().light).unwrap();
        for pointer in ["/colors/primary/foreground", "/focus_ring", "/shadow"] {
            let mut json = theme.clone();
            let (parent, key) = pointer.rsplit_once('/').unwrap();
            json.pointer_mut(parent)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(key);
            assert!(
                serde_json::from_value::<Theme>(json).is_err(),
                "{pointer} is required"
            );
        }
    }
}
