//! A small rounded label for a status, a count or a version, like shadcn/ui's badge.
//! Badges come in one size; change the fields for another.

use super::button::ButtonIcon;
use super::content::{Row, Side, Slot};
use super::focus;
use egui::{Color32, CornerRadius, Sense, Stroke, StrokeKind, Ui};

use crate::{
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    font::weight::FontWeight,
    theme::{BadgePalette, BadgeVariant, Color, Theme},
};

#[derive(Clone)]
pub struct Style {
    /// Drawn only when `Options::sense` makes the badge focusable.
    pub focus_ring: crate::theme::FocusRing,
    pub height: f32,
    pub padding_x: f32,
    pub text_size: f32,
    /// The text's weight; `Medium` by default.
    pub font_weight: FontWeight,
    pub icon_size: f32,
    /// Space between the icons, the spinner and the text.
    pub gap: f32,
    /// Fully rounded (255) by default.
    pub corner_radius: CornerRadius,
    pub palette: BadgePalette,
    pub icon_left: ButtonIcon,
    pub icon_right: ButtonIcon,
}

impl Style {
    /// With `color: None` the badge uses the theme's foreground and grays, like a
    /// button without a color.
    pub fn new(
        theme: &Theme,
        color: Option<Color>,
        variant: BadgeVariant,
        icon_left: ButtonIcon,
        icon_right: ButtonIcon,
    ) -> Self {
        Self {
            focus_ring: theme.focus_ring,
            height: 20.0,
            padding_x: 8.0,
            text_size: 12.0,
            font_weight: FontWeight::Medium,
            icon_size: 12.0,
            gap: 4.0,
            corner_radius: CornerRadius::same(255),
            palette: match_badge_palette(theme, color, variant),
            icon_left,
            icon_right,
        }
    }

    fn plain(theme: &Theme, color: Option<Color>, variant: BadgeVariant) -> Self {
        Self::new(theme, color, variant, ButtonIcon::None, ButtonIcon::None)
    }

    pub fn new_solid(theme: &Theme) -> Self {
        Self::plain(theme, None, BadgeVariant::Solid)
    }

    pub fn new_solid_color(theme: &Theme, color: Color) -> Self {
        Self::plain(theme, Some(color), BadgeVariant::Solid)
    }

    pub fn new_surface(theme: &Theme) -> Self {
        Self::plain(theme, None, BadgeVariant::Surface)
    }

    pub fn new_surface_color(theme: &Theme, color: Color) -> Self {
        Self::plain(theme, Some(color), BadgeVariant::Surface)
    }

    pub fn new_outline(theme: &Theme) -> Self {
        Self::plain(theme, None, BadgeVariant::Outline)
    }

    pub fn new_outline_color(theme: &Theme, color: Color) -> Self {
        Self::plain(theme, Some(color), BadgeVariant::Outline)
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn padding_x(mut self, padding_x: f32) -> Self {
        self.padding_x = padding_x;
        self
    }

    pub fn text_size(mut self, text_size: f32) -> Self {
        self.text_size = text_size;
        self
    }

    pub fn font_weight(mut self, font_weight: FontWeight) -> Self {
        self.font_weight = font_weight;
        self
    }

    pub fn icon_size(mut self, icon_size: f32) -> Self {
        self.icon_size = icon_size;
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.corner_radius = corner_radius;
        self
    }

    pub fn palette(mut self, palette: BadgePalette) -> Self {
        self.palette = palette;
        self
    }

    pub fn icon_left(mut self, icon_left: ButtonIcon) -> Self {
        self.icon_left = icon_left;
        self
    }

    pub fn icon_right(mut self, icon_right: ButtonIcon) -> Self {
        self.icon_right = icon_right;
        self
    }
}

/// The colors [`Style::new`] picks: a color scale's are like a button's of the same
/// variant; without one, solid is the foreground, surface a muted gray and outline the
/// page background inside a gray border.
pub fn match_badge_palette(
    theme: &Theme,
    color: Option<Color>,
    variant: BadgeVariant,
) -> BadgePalette {
    match color {
        Some(color) => color.to_badge_palette(variant),
        None => match variant {
            BadgeVariant::Solid => BadgePalette {
                fill: theme.colors.fg.base,
                text_color: theme.colors.bg.base,
                stroke: Stroke::NONE,
            },
            BadgeVariant::Surface => BadgePalette {
                fill: theme.colors.gray.l0,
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

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    /// Shows a spinner, in place of the icon at `spinner_side`; `false` by default.
    pub loading: bool,
    /// Where the spinner goes while loading; `Side::Start` (default) before the text.
    pub spinner_side: Side,
    /// `Sense::hover()` (default) keeps the badge inert; pass `Sense::click()` to make
    /// it a button.
    pub sense: Sense,
    /// Screen-reader name, like `aria-label`; never drawn. `None` (default) uses the text.
    pub aria_label: Option<&'a str>,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            loading: false,
            spinner_side: Side::Start,
            sense: Sense::hover(),
            aria_label: None,
        }
    }
}
impl<'a> Options<'a> {
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn spinner_side(mut self, side: Side) -> Self {
        self.spinner_side = side;
        self
    }

    pub fn sense(mut self, sense: Sense) -> Self {
        self.sense = sense;
        self
    }

    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }
}

/// Draws `text` in a badge. Screen readers read it as a label, or a button when
/// `options.sense` makes it clickable, and as busy while loading.
pub fn render(ui: &mut Ui, text: &str, style: Style, options: Options<'_>) -> egui::Response {
    let has_text = !text.is_empty();
    let row = Row {
        start: Slot::pick(
            options.loading,
            options.spinner_side,
            Side::Start,
            &style.icon_left,
        ),
        end: Slot::pick(
            options.loading,
            options.spinner_side,
            Side::End,
            &style.icon_right,
        ),
        icon_size: style.icon_size,
        gap: style.gap,
    };
    let text_color = style.palette.text_color;
    let font_family = FONT_MANAGER.get_egui_font_family(
        ui.ctx(),
        DEFAULT_FONT_FAMILY_ALIAS,
        style.font_weight,
        false,
    );
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        egui::FontId::new(style.text_size, font_family),
        text_color,
    );
    let content_width = row.width(has_text.then(|| galley.size().x));
    let size = egui::vec2(content_width + style.padding_x * 2.0, style.height);
    let (rect, response) = ui.allocate_exact_size(size, options.sense);

    let role = if options.sense.is_focusable() {
        egui::Role::Button
    } else {
        egui::Role::Label
    };
    response.widget_info(|| {
        egui::WidgetInfo::labeled(role, ui.is_enabled(), options.aria_label.unwrap_or(text))
    });
    if options.loading {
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
    if options.sense.senses_click() {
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

    fn icon(source: egui::ImageSource<'static>) -> ButtonIcon {
        ButtonIcon::Some(source)
    }

    #[test]
    fn loading_button_spinner_takes_the_icon_place_on_its_side() {
        let ctx = egui::Context::default();
        let theme = theme();
        let style = || {
            button::Style::new_solid_md(&theme)
                .icon_left(icon(ICONS.close.clone()))
                .icon_right(icon(ICONS.close.clone()))
        };
        let render = |state, side| {
            frame(&ctx, |ui| {
                button::render(
                    ui,
                    "Save",
                    style(),
                    button::Options::default().state(state).spinner_side(side),
                )
            })
        };
        let (idle, idle_shapes) = render(button::ButtonState::None, Side::Start);
        assert_eq!(spinner_x(&idle_shapes), None);
        for side in [Side::Start, Side::End] {
            let (loading, shapes) = render(button::ButtonState::Loading, side);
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
    fn loading_button_without_icons_defaults_to_a_spinner_at_the_start() {
        let ctx = egui::Context::default();
        let theme = theme();
        let (idle, _) = frame(&ctx, |ui| {
            button::render(
                ui,
                "Save",
                button::Style::new_solid_md(&theme),
                Default::default(),
            )
        });
        let (loading, shapes) = frame(&ctx, |ui| {
            button::render(
                ui,
                "Save",
                button::Style::new_solid_md(&theme),
                button::Options::default().state(button::ButtonState::Loading),
            )
        });
        let style = button::Style::new_solid_md(&theme);
        assert_eq!(
            loading.rect.width(),
            idle.rect.width() + style.icon_size + style.gap,
            "with no icon to replace, the spinner adds its own room"
        );
        assert!(spinner_x(&shapes).unwrap() < loading.rect.center().x);
    }

    #[test]
    fn badge_is_one_rounded_size_and_hugs_its_content() {
        let ctx = egui::Context::default();
        let theme = theme();
        let (plain, shapes) = frame(&ctx, |ui| {
            render(ui, "v0.4.0", Style::new_outline(&theme), Default::default())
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
            render(
                ui,
                "v0.4.0",
                Style::new_outline(&theme).icon_left(icon(ICONS.close.clone())),
                Default::default(),
            )
        });
        assert_eq!(with_icon.rect.width(), plain.rect.width() + 12.0 + 4.0);
        assert!(!plain.sense.is_focusable(), "badges are inert by default");
    }

    #[test]
    fn badge_palettes_follow_button_colors() {
        let theme = theme();
        let red = theme.colors.red;
        let solid = Style::new_solid(&theme).palette;
        assert_eq!(
            (solid.fill, solid.text_color),
            (theme.colors.fg.base, theme.colors.bg.base)
        );
        let surface = Style::new_surface(&theme).palette;
        assert_eq!(
            (surface.fill, surface.text_color),
            (theme.colors.gray.l0, theme.colors.fg.base)
        );
        let solid = Style::new_solid_color(&theme, red).palette;
        assert_eq!((solid.fill, solid.text_color), (red.l6, red.foreground));
        let surface = Style::new_surface_color(&theme, red).palette;
        assert_eq!((surface.fill, surface.text_color), (red.l0, red.l6));
        let outline = Style::new_outline_color(&theme, red).palette;
        assert_eq!(outline.fill, Color32::TRANSPARENT);
        assert_eq!((outline.text_color, outline.stroke.color), (red.l6, red.l6));
    }

    #[test]
    fn loading_badge_is_a_busy_label_with_its_spinner_on_the_chosen_side() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme = theme();
        let style = || Style::new_surface(&theme).icon_right(icon(ICONS.close.clone()));
        let (idle, _) = frame(&ctx, |ui| {
            render(ui, "Generating", style(), Default::default())
        });
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            render(
                ui,
                "Generating",
                style(),
                Options::default().loading(true).spinner_side(Side::End),
            );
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
