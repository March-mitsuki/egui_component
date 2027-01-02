//! A small rounded label for a status, a count or a version, like shadcn/ui's badge.
//! Badges come in one size; change the style's fields for another.

use super::content::{Row, Side, Slot};
use super::focus;
use egui::{Color32, CornerRadius, ImageSource, Response, Sense, Stroke, StrokeKind, Ui, Widget};

use crate::{
    font::{Font, FontWeight},
    theme::{BadgePalette, BadgeVariant, Color, FocusRing, Theme},
};

/// How a [`Badge`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct BadgeStyle {
    pub palette: BadgePalette,
    /// Height of the badge, or more when the content and `inner_margin` need it.
    pub min_height: f32,
    /// Space between the edge and the content; top and bottom count only when they
    /// make the badge taller than `min_height`.
    pub inner_margin: egui::Margin,
    /// The text's font; 12 points, `Medium` weight by default.
    pub font: Font,
    pub icon_size: f32,
    /// Space between the icons, the spinner and the text.
    pub icon_spacing: f32,
    /// Fully rounded (255) by default.
    pub corner_radius: CornerRadius,
    /// Drawn only when [`Badge::sense`] makes the badge focusable.
    pub focus_ring: FocusRing,
}
style_builder! {
    /// The theme's badge. With `color: None` it uses the theme's foreground and grays,
    /// like a button without a color; a color scale's palette is like a button's of the
    /// same variant.
    BadgeStyle => BadgeStyleBuilder {
        /// Which variant; `BadgeVariant::Surface` unless set.
        variant: BadgeVariant = BadgeVariant::Surface,
        ? /// A color scale from the theme, such as `colors.red`, or `None`; without one it uses the foreground and grays.
        color: Color,
        ~ /// The font to draw with, as [`set_default`](crate::font::set_default) names
        /// one; the default fonts unless set.
        font_family: std::borrow::Cow<'static, str>,
    }
    |theme, b| {
        let mut style = BadgeStyle::of(theme, b.variant, b.color);
        style.font.family = b.font_family;
        style
    }
}

impl BadgeStyle {
    pub(crate) fn of(theme: &Theme, variant: BadgeVariant, color: Option<Color>) -> Self {
        Self {
            palette: palette(theme, color, variant),
            min_height: 20.0,
            inner_margin: egui::Margin::symmetric(8, 0),
            font: Font::new(12.0, FontWeight::Medium),
            icon_size: 12.0,
            icon_spacing: 4.0,
            corner_radius: CornerRadius::same(255),
            focus_ring: theme.focus_ring,
        }
    }
}

/// Without a color, solid is the foreground, surface a muted gray and outline the page
/// background inside a gray border.
fn palette(theme: &Theme, color: Option<Color>, variant: BadgeVariant) -> BadgePalette {
    match color {
        Some(color) => color.to_badge_palette(variant),
        None => match variant {
            BadgeVariant::Solid => BadgePalette {
                fill: theme.colors.fg.base,
                text_color: theme.colors.bg.base,
                stroke: Stroke::NONE,
            },
            BadgeVariant::Surface => BadgePalette {
                fill: theme.colors.gray.l1,
                text_color: theme.colors.fg.base,
                stroke: Stroke::NONE,
            },
            BadgeVariant::Outline => BadgePalette {
                fill: theme.colors.bg.base,
                text_color: theme.colors.fg.base,
                stroke: Stroke::new(1.0_f32, theme.colors.gray.l2),
            },
        },
    }
}

/// A badge with text and optional icons. Screen readers read it as a label, or a
/// button when [`Badge::sense`] makes it clickable, and as busy while loading.
///
/// ```ignore
/// ui.add(Badge::new("v0.6.0").style(BadgeStyle::builder().variant(BadgeVariant::Outline).build(ui)));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct Badge<'a> {
    text: String,
    style: Option<BadgeStyle>,
    icon_left: Option<ImageSource<'a>>,
    icon_right: Option<ImageSource<'a>>,
    loading: bool,
    spinner_side: Side,
    sense: Sense,
    aria_label: Option<String>,
}
impl<'a> Badge<'a> {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: None,
            icon_left: None,
            icon_right: None,
            loading: false,
            spinner_side: Side::Start,
            sense: Sense::hover(),
            aria_label: None,
        }
    }

    /// Defaults to `BadgeStyle::builder().build(ui)` with `Surface` and no color.
    pub fn style(mut self, style: BadgeStyle) -> Self {
        self.style = Some(style);
        self
    }

    pub fn icon_left(mut self, icon: impl Into<ImageSource<'a>>) -> Self {
        self.icon_left = Some(icon.into());
        self
    }

    pub fn icon_right(mut self, icon: impl Into<ImageSource<'a>>) -> Self {
        self.icon_right = Some(icon.into());
        self
    }

    /// Shows a spinner in place of the icon at [`Badge::spinner_side`].
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Where the spinner goes while loading; `Side::Start` (default) before the text.
    pub fn spinner_side(mut self, side: Side) -> Self {
        self.spinner_side = side;
        self
    }

    /// `Sense::hover()` (default) keeps the badge inert; pass `Sense::click()` to make
    /// it a button.
    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }

    /// Screen-reader name, like `aria-label`; never drawn. Without it the text is read.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}
impl Widget for Badge<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| BadgeStyle::builder().build(ui));
        draw(ui, &self, &style)
    }
}

fn draw(ui: &mut Ui, badge: &Badge<'_>, style: &BadgeStyle) -> Response {
    let text = badge.text.as_str();
    let has_text = !text.is_empty();
    let row = Row {
        start: Slot::pick(
            badge.loading,
            badge.spinner_side,
            Side::Start,
            badge.icon_left.as_ref(),
        ),
        end: Slot::pick(
            badge.loading,
            badge.spinner_side,
            Side::End,
            badge.icon_right.as_ref(),
        ),
        icon_size: style.icon_size,
        gap: style.icon_spacing,
    };
    let text_color = style.palette.text_color;
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), style.font.font_id(ui.ctx()), text_color);
    let content_width = row.width(has_text.then(|| galley.size().x));
    let content_height = galley.size().y.max(style.icon_size);
    let size = egui::vec2(
        content_width + style.inner_margin.sum().x,
        style
            .min_height
            .max(content_height + style.inner_margin.sum().y),
    );
    let (rect, response) = ui.allocate_exact_size(size, badge.sense);

    let role = if badge.sense.is_focusable() {
        egui::Role::Button
    } else {
        egui::Role::Label
    };
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            role,
            ui.is_enabled(),
            badge.aria_label.as_deref().unwrap_or(text),
        )
    });
    if badge.loading {
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_busy());
    }

    if ui.is_rect_visible(rect) {
        let fill = style.palette.fill;
        if fill != Color32::TRANSPARENT || style.palette.stroke.width > 0.0 {
            ui.painter().rect(
                rect,
                style.corner_radius,
                fill,
                style.palette.stroke,
                StrokeKind::Inside,
            );
        }
        row.paint(
            ui,
            rect.center().x - content_width / 2.0,
            rect.center().y,
            has_text.then_some(&galley),
            text_color,
        );
    }
    focus::ring(ui, &response, rect, style.corner_radius, style.focus_ring);
    if badge.sense.senses_click() {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::button;
    use crate::{icon::ICONS, theme::UiTheme};
    use egui::accesskit::Role;

    fn theme() -> Theme {
        UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light
    }

    /// Runs one frame and returns the response and the shapes painted.
    fn frame(
        ctx: &egui::Context,
        draw: impl FnOnce(&mut Ui) -> egui::Response,
    ) -> (egui::Response, Vec<egui::Shape>) {
        let mut draw = Some(draw);
        let mut response = None;
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            response = Some((draw.take().unwrap())(ui));
        });
        output.textures_delta.clear();
        let shapes = output.shapes.into_iter().map(|c| c.shape).collect();
        (response.unwrap(), shapes)
    }

    /// The mean x of the spinner's arc, the only path a button or badge paints.
    fn spinner_x(shapes: &[egui::Shape]) -> Option<f32> {
        shapes.iter().find_map(|shape| match shape {
            egui::Shape::Path(path) => {
                Some(path.points.iter().map(|p| p.x).sum::<f32>() / path.points.len() as f32)
            }
            _ => None,
        })
    }

    #[test]
    fn loading_button_spinner_takes_the_icon_place_on_its_side() {
        let ctx = egui::Context::default();
        let render = |loading, side| {
            frame(&ctx, |ui| {
                ui.add(
                    button::Button::new("Save")
                        .icon_left(ICONS.close.clone())
                        .icon_right(ICONS.close.clone())
                        .loading(loading)
                        .spinner_side(side),
                )
            })
        };
        let (idle, idle_shapes) = render(false, Side::Start);
        assert_eq!(spinner_x(&idle_shapes), None);
        for side in [Side::Start, Side::End] {
            let (loading, shapes) = render(true, side);
            assert_eq!(
                loading.rect.width(),
                idle.rect.width(),
                "the spinner replaces the {side:?} icon, so the button keeps its width"
            );
            let x = spinner_x(&shapes).expect("a loading button spins");
            match side {
                Side::Start => assert!(x < loading.rect.center().x),
                Side::End => assert!(x > loading.rect.center().x),
            }
        }
    }

    #[test]
    fn a_spinner_asks_for_frames_only_in_view() {
        let ctx = egui::Context::default();
        let run = |in_view: bool| {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                if !in_view {
                    let away = egui::pos2(5000.0, 5000.0);
                    ui.set_clip_rect(egui::Rect::from_min_size(away, egui::vec2(9.0, 9.0)));
                }
                ui.add(button::Button::new("Save").loading(true));
                ui.add(Badge::new("Saving").loading(true));
            });
            output.textures_delta.clear();
            let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
            delay.is_zero()
        };
        assert!(run(true));
        // Each request draws twice, so the one before still counts once.
        run(false);
        assert!(!run(false), "out of view");
        assert!(run(true), "back in view");
    }

    #[test]
    fn loading_button_without_icons_defaults_to_a_spinner_at_the_start() {
        let ctx = egui::Context::default();
        let theme = theme();
        let (idle, _) = frame(&ctx, |ui| ui.add(button::Button::new("Save")));
        let (loading, shapes) = frame(&ctx, |ui| ui.add(button::Button::new("Save").loading(true)));
        let metrics = crate::theme::ButtonMetrics::of(&theme, crate::theme::ButtonSize::Md);
        assert_eq!(
            loading.rect.width(),
            idle.rect.width() + metrics.icon_size + metrics.icon_spacing,
            "with no icon to replace, the spinner adds its own room"
        );
        assert!(spinner_x(&shapes).unwrap() < loading.rect.center().x);
    }

    #[test]
    fn badge_is_one_rounded_size_and_hugs_its_content() {
        let ctx = egui::Context::default();
        let theme = theme();
        let (plain, shapes) = frame(&ctx, |ui| {
            ui.add(Badge::new("v0.4.0").style(BadgeStyle::of(&theme, BadgeVariant::Outline, None)))
        });
        assert_eq!(plain.rect.height(), 20.0);
        let border = shapes
            .iter()
            .find_map(|s| match s {
                egui::Shape::Rect(r) => Some(r.clone()),
                _ => None,
            })
            .expect("an outline badge paints its box");
        assert_eq!(border.corner_radius, CornerRadius::same(255));
        assert_eq!(border.stroke.color, theme.colors.gray.l2);
        assert_eq!(border.fill, theme.colors.bg.base);

        let (with_icon, _) = frame(&ctx, |ui| {
            ui.add(
                Badge::new("v0.4.0")
                    .style(BadgeStyle::of(&theme, BadgeVariant::Outline, None))
                    .icon_left(ICONS.close.clone()),
            )
        });
        assert_eq!(with_icon.rect.width(), plain.rect.width() + 12.0 + 4.0);
        assert!(!plain.sense.is_focusable(), "badges are inert by default");
    }

    #[test]
    fn badge_palettes_follow_button_colors() {
        let theme = theme();
        let red = theme.colors.red;
        let solid = BadgeStyle::of(&theme, BadgeVariant::Solid, None).palette;
        assert_eq!(
            (solid.fill, solid.text_color),
            (theme.colors.fg.base, theme.colors.bg.base)
        );
        let surface = BadgeStyle::of(&theme, BadgeVariant::Surface, None).palette;
        assert_eq!(
            (surface.fill, surface.text_color),
            (theme.colors.gray.l1, theme.colors.fg.base)
        );
        let solid = BadgeStyle::of(&theme, BadgeVariant::Solid, Some(red)).palette;
        assert_eq!((solid.fill, solid.text_color), (red.l6, red.foreground));
        let surface = BadgeStyle::of(&theme, BadgeVariant::Surface, Some(red)).palette;
        assert_eq!((surface.fill, surface.text_color), (red.l0, red.l6));
        let outline = BadgeStyle::of(&theme, BadgeVariant::Outline, Some(red)).palette;
        assert_eq!(outline.fill, Color32::TRANSPARENT);
        assert_eq!((outline.text_color, outline.stroke.color), (red.l6, red.l6));
    }

    #[test]
    fn loading_badge_is_a_busy_label_with_its_spinner_on_the_chosen_side() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = theme();
        let badge = || {
            Badge::new("Generating")
                .style(BadgeStyle::of(&theme, BadgeVariant::Surface, None))
                .icon_right(ICONS.close.clone())
        };
        let (idle, _) = frame(&ctx, |ui| ui.add(badge()));
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.add(badge().loading(true).spinner_side(Side::End));
        });
        output.textures_delta.clear();
        let nodes = output.platform_output.accesskit_update.unwrap().nodes;
        let label = nodes
            .iter()
            .map(|(_, n)| n)
            .find(|n| n.role() == Role::Label && n.value() == Some("Generating"))
            .expect("a badge is read as its text");
        assert!(label.is_busy());
        let shapes: Vec<_> = output.shapes.into_iter().map(|c| c.shape).collect();
        let x = spinner_x(&shapes).expect("a loading badge spins");
        assert!(x > idle.rect.center().x);
    }
}
