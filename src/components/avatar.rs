use super::focus;
use crate::theme::{AvatarSize, FocusRing, Theme};
use egui::{Color32, ImageSource, Response, Sense, Ui, Widget};

/// How an [`Avatar`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct AvatarStyle {
    /// The circle's diameter.
    pub size: f32,
    /// The circle behind the initial, seen while the image loads or when it fails.
    pub fill: Color32,
    /// The initial's color.
    pub text_color: Color32,
    pub focus_ring: FocusRing,
}
style_builder! {
    /// The theme's avatar at `size`: a muted circle with the initial, like shadcn/ui's
    /// avatar fallback.
    AvatarStyle => AvatarStyleBuilder {
        /// Which size; `AvatarSize::Md` unless set.
        size: AvatarSize = AvatarSize::Md,
    }
    |theme, b| AvatarStyle::of(theme, b.size)
}

impl AvatarStyle {
    pub(crate) fn of(theme: &Theme, size: AvatarSize) -> Self {
        let size = match size {
            AvatarSize::Sm => theme.avatar.sm.size,
            AvatarSize::Md => theme.avatar.md.size,
            AvatarSize::Lg => theme.avatar.lg.size,
        };
        Self {
            size,
            fill: theme.colors.gray.l1,
            text_color: theme.colors.fg.subtle,
            focus_ring: theme.focus_ring,
        }
    }
}

/// A round picture of a person, with their initial while the image loads or when it
/// fails. Screen readers announce the name, like an `<img alt>`, or a button when
/// clickable.
///
/// ```ignore
/// ui.add(Avatar::new("Ada").image("https://example.com/ada.png"));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct Avatar<'a> {
    name: String,
    image: Option<ImageSource<'a>>,
    style: Option<AvatarStyle>,
    sense: Sense,
}
impl<'a> Avatar<'a> {
    /// `name`'s first character is the fallback initial.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            image: None,
            style: None,
            sense: Sense::hover(),
        }
    }

    /// The picture, such as an `http(s)://` or `file://` URI. Loading one needs the
    /// matching egui_extras image loaders enabled in your app and
    /// `egui_extras::install_image_loaders` called once.
    pub fn image(mut self, image: impl Into<ImageSource<'a>>) -> Self {
        self.image = Some(image.into());
        self
    }

    /// Defaults to `AvatarStyle::builder().build(ui)` at [`AvatarSize::Md`].
    pub fn style(mut self, style: AvatarStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// `Sense::hover()` (default) keeps the avatar inert; pass `Sense::click()` to make
    /// it a button named after the name.
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }
}
impl Widget for Avatar<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| AvatarStyle::builder().build(ui));
        draw(ui, self, &style)
    }
}

fn draw(ui: &mut Ui, avatar: Avatar<'_>, style: &AvatarStyle) -> Response {
    let name = avatar.name;
    let size = egui::vec2(style.size, style.size);
    let (rect, response) = ui.allocate_at_least(size, avatar.sense);
    // Screen readers announce the name, like an <img alt>, or a button when clickable.
    let role = if avatar.sense.is_focusable() {
        egui::Role::Button
    } else {
        egui::Role::Image
    };
    response.widget_info(|| egui::WidgetInfo::labeled(role, ui.is_enabled(), &name));

    // 用作用域块隔离 painter 借用
    {
        let painter = ui.painter();
        painter.circle_filled(rect.center(), style.size / 2.0, style.fill);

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

    if let Some(image) = avatar.image {
        egui::Image::new(image)
            .corner_radius(style.size / 2.0)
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
