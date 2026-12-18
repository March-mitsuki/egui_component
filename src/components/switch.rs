//! An on/off switch.
//!
//! Space toggles a focused switch; Enter does not, matching checkbox, so Enter
//! stays free for form submission.
use super::focus;
use egui::{Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, emath::GuiRounding};

use crate::theme::{Color, Theme};

#[derive(Clone)]
pub struct Style {
    pub focus_ring: crate::theme::FocusRing,
    pub height: f32,
    pub width: f32,
    pub on_bg: Color32,
    pub off_bg: Color32,
    pub knob_color: Color32,
}

impl Style {
    pub fn new(theme: &Theme) -> Self {
        Self {
            height: 18.0,
            width: 32.0,
            on_bg: theme.colors.primary.l6,
            off_bg: super::utils::control_border(theme),
            knob_color: theme.colors.primary.foreground,
            focus_ring: theme.focus_ring,
        }
    }

    pub fn new_sm(theme: &Theme) -> Self {
        Self {
            height: 14.0,
            width: 24.0,
            on_bg: theme.colors.primary.l6,
            off_bg: super::utils::control_border(theme),
            knob_color: theme.colors.primary.foreground,
            focus_ring: theme.focus_ring,
        }
    }

    pub fn new_md(theme: &Theme) -> Self {
        Self::new(theme)
    }

    pub fn new_lg(theme: &Theme) -> Self {
        Self {
            height: 22.0,
            width: 40.0,
            on_bg: theme.colors.primary.l6,
            off_bg: super::utils::control_border(theme),
            knob_color: theme.colors.primary.foreground,
            focus_ring: theme.focus_ring,
        }
    }

    pub fn new_sm_color(theme: &Theme, color: Color) -> Self {
        Self {
            height: 14.0,
            width: 24.0,
            on_bg: color.l6,
            off_bg: super::utils::control_border(theme),
            knob_color: color.foreground,
            focus_ring: theme.focus_ring,
        }
    }

    pub fn new_md_color(theme: &Theme, color: Color) -> Self {
        Self {
            height: 18.0,
            width: 32.0,
            on_bg: color.l6,
            off_bg: super::utils::control_border(theme),
            knob_color: color.foreground,
            focus_ring: theme.focus_ring,
        }
    }

    pub fn new_lg_color(theme: &Theme, color: Color) -> Self {
        Self {
            height: 22.0,
            width: 40.0,
            on_bg: color.l6,
            off_bg: super::utils::control_border(theme),
            knob_color: color.foreground,
            focus_ring: theme.focus_ring,
        }
    }

    pub fn on_bg(mut self, color: Color32) -> Self {
        self.on_bg = color;
        self
    }

    pub fn off_bg(mut self, color: Color32) -> Self {
        self.off_bg = color;
        self
    }

    pub fn knob_color(mut self, color: Color32) -> Self {
        self.knob_color = color;
        self
    }
}

/// Behavior of [`render`], separate from visual styling.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    pub disabled: bool,
    /// Screen-reader name, like `aria-label`; never drawn. `None` (default) leaves the
    /// switch unnamed, or named by its [`field`](super::field) label.
    pub aria_label: Option<&'a str>,
}
impl<'a> Options<'a> {
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Name the switch for screen readers, e.g. "Dark mode". A switch draws no text,
    /// so give it a name unless a [`field`](super::field) label names it.
    pub fn aria_label(mut self, label: &'a str) -> Self {
        self.aria_label = Some(label);
        self
    }
}

pub fn render(ui: &mut Ui, on: &mut bool, style: Style, options: Options<'_>) -> Response {
    let size = egui::vec2(style.width, style.height);
    let sense = if options.disabled {
        Sense::hover()
    } else {
        Sense::click()
    };
    let (rect, mut response) = ui.allocate_exact_size(size, sense);
    // The painter rounds the track to whole pixels but not the knob, so a switch placed
    // half a pixel down, as one centered in a taller row can be, drew its knob off the
    // track's center. Round here so both use the same rect.
    let rect = rect.round_to_pixels(ui.pixels_per_point());

    if super::activation::toggle_requested(ui, &response) && !options.disabled {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Switch,
            !options.disabled && ui.is_enabled(),
            *on,
            options.aria_label.unwrap_or_default(),
        )
    });

    // Smooth transition animations
    let animation_factor = ui.ctx().animate_bool_with_time(response.id, *on, 0.15);

    let active_fill = style.on_bg;
    let inactive_bg = style.off_bg;

    // Background color (disabled has opacity adjustment)
    let fill_color = if options.disabled {
        let base = if *on { active_fill } else { inactive_bg };
        base.gamma_multiply(0.4)
    } else {
        let active_rgba = egui::Rgba::from(active_fill);
        let inactive_rgba = egui::Rgba::from(inactive_bg);
        let mixed_rgba = inactive_rgba * (1.0 - animation_factor) + active_rgba * animation_factor;
        Color32::from(mixed_rgba)
    };

    // Draw track
    let corner_radius = CornerRadius::same((rect.height() / 2.0).round() as u8);
    ui.painter().rect(
        rect,
        corner_radius,
        fill_color,
        Stroke::NONE,
        StrokeKind::Inside,
    );

    // Draw knob
    let margin = 1.5;
    let r = (style.height - 2.0 * margin) / 2.0;
    let x_start = rect.left() + margin + r;
    let x_end = rect.right() - margin - r;
    let knob_center_x = x_start + (x_end - x_start) * animation_factor;
    let knob_center = egui::pos2(knob_center_x, rect.center().y);

    let knob_color = if options.disabled {
        style.knob_color.gamma_multiply(0.6)
    } else {
        style.knob_color
    };

    // Knob shadow
    if !options.disabled {
        let shadow_center = knob_center + egui::vec2(0.0, 1.0);
        ui.painter()
            .circle_filled(shadow_center, r, Color32::from_black_alpha(24));
    }

    ui.painter().circle_filled(knob_center, r, knob_color);

    focus::ring(ui, &response, rect, corner_radius, style.focus_ring);
    if options.disabled {
        response.on_hover_cursor(egui::CursorIcon::NotAllowed)
    } else {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::UiTheme;
    use egui::{Event, Key, Modifiers, RawInput};

    fn key(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn pass(ctx: &egui::Context, events: Vec<Event>, on: &mut bool, style: &Style) -> Response {
        let mut out = None;
        ctx.run_ui(
            RawInput {
                events,
                ..Default::default()
            },
            |ui| out = Some(render(ui, on, style.clone(), Options::default())),
        )
        .textures_delta
        .clear();
        out.unwrap()
    }

    /// Placed half a pixel down, the knob stays on the center of the track the painter
    /// draws, which is rounded to whole pixels.
    #[test]
    fn the_knob_is_centered_on_the_track_at_half_a_pixel() {
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            ui.add_space(10.5 - ui.spacing().item_spacing.y);
            render(ui, &mut false, Style::new(&theme), Options::default());
        });
        output.textures_delta.clear();
        let mut track = None;
        let mut knob = None;
        for shape in &output.shapes {
            match &shape.shape {
                egui::Shape::Rect(r) => track = Some(r.rect.round_to_pixels(1.0)),
                egui::Shape::Circle(c) => knob = Some(c.center),
                _ => {}
            }
        }
        let (track, knob) = (track.unwrap(), knob.unwrap());
        assert_eq!(knob.y, track.center().y, "{track:?} {knob:?}");
    }

    #[test]
    fn space_toggles_but_enter_does_not() {
        let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light;
        let ctx = egui::Context::default();
        let style = Style::new(&theme);
        let mut on = false;
        pass(&ctx, vec![], &mut on, &style).request_focus();
        pass(&ctx, vec![], &mut on, &style);
        pass(&ctx, vec![key(Key::Enter)], &mut on, &style);
        assert!(!on, "Enter is for form submission");
        let r = pass(&ctx, vec![key(Key::Space)], &mut on, &style);
        assert!(on && r.changed());
    }
}
