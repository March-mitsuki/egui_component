use super::focus;
use crate::theme::{AvatarSize, Theme};
use egui::{Color32, Response, Sense, Ui};

pub struct Style {
    pub focus_ring: crate::theme::FocusRing,
    pub size: f32,
    pub bg_color: Color32,
    pub text_color: Color32,
}

impl Style {
    pub fn new(theme: &Theme, size: AvatarSize) -> Self {
        let size = match size {
            AvatarSize::Sm => theme.avatar.sm.size,
            AvatarSize::Md => theme.avatar.md.size,
            AvatarSize::Lg => theme.avatar.lg.size,
        };
        Self {
            focus_ring: theme.focus_ring,
            size,
            // A muted circle with the initial, like shadcn/ui's avatar fallback.
            bg_color: theme.colors.gray.l1,
            text_color: theme.colors.fg.subtle,
            // Avatars are not Tab stops unless made clickable with `.sense(...)`.
        }
    }

    pub fn new_sm(theme: &Theme) -> Self {
        Self::new(theme, AvatarSize::Sm)
    }

    pub fn new_md(theme: &Theme) -> Self {
        Self::new(theme, AvatarSize::Md)
    }

    pub fn new_lg(theme: &Theme) -> Self {
        Self::new(theme, AvatarSize::Lg)
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn bg_color(mut self, color: Color32) -> Self {
        self.bg_color = color;
        self
    }

    pub fn text_color(mut self, color: Color32) -> Self {
        self.text_color = color;
        self
    }
}

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug)]
pub struct Options {
    /// `Sense::hover()` (default) keeps the avatar inert; pass `Sense::click()` to make it a
    /// button named after `name`.
    pub sense: Sense,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            sense: Sense::hover(),
        }
    }
}
impl Options {
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }
}

/// ## Arguments
///   - `ui`: The UI to render the avatar on.
///   - `url`: The URL of the avatar, e.g. 'http(s)://' or 'file://'. Loading it requires the
///     matching egui_extras image loaders (e.g. `http`, `file`, `image`) enabled in your app
///     and `egui_extras::install_image_loaders` called once.
///   - `name`: The name of the avatar. Uses the first character as default if image fails.
///   - `style`: The style of the avatar.
pub fn render(
    ui: &mut Ui,
    url: impl Into<String>,
    name: impl Into<String>,
    style: Style,
    options: Options,
) -> Response {
    let url = url.into();
    let name = name.into();
    let size = egui::vec2(style.size, style.size);
    let (rect, response) = ui.allocate_at_least(size, options.sense);
    // Screen readers announce the name, like an <img alt>, or a button when clickable.
    let role = if options.sense.is_focusable() {
        egui::Role::Button
    } else {
        egui::Role::Image
    };
    response.widget_info(|| egui::WidgetInfo::labeled(role, ui.is_enabled(), &name));

    // 用作用域块隔离 painter 借用
    {
        let painter = ui.painter();
        painter.circle_filled(rect.center(), style.size / 2.0, style.bg_color);

        let first_char = name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();

        if !first_char.is_empty() {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                first_char,
                egui::FontId::proportional(style.size * 0.45),
                style.text_color,
            );
        }
    } // painter 借用在此结束

    if !url.is_empty() {
        egui::Image::new(&url)
            .corner_radius(style.size / 2.0) // 根据你的 egui 版本调整类型
            .paint_at(ui, rect);
    }

    focus::circle(
        ui,
        &response,
        rect.center(),
        style.size / 2.0,
        style.focus_ring,
    );
    response
}
