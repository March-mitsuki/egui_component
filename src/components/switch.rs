//! An on/off switch.
//!
//! Space toggles a focused switch; Enter does not, matching checkbox, so Enter
//! stays free for form submission.
use super::focus;
use egui::{
    Color32, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui, Widget, emath::GuiRounding,
};

use crate::theme::{Color, FocusRing, SwitchSize, Theme};

/// How a [`Switch`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct SwitchStyle {
    pub width: f32,
    pub height: f32,
    /// The track while on.
    pub on_fill: Color32,
    /// The track while off.
    pub off_fill: Color32,
    pub knob_color: Color32,
    pub focus_ring: FocusRing,
}
style_builder! {
    /// The theme's switch at `size`, filled with `color` while on; `None` is the
    /// primary color.
    SwitchStyle => SwitchStyleBuilder {
        /// Which size; `SwitchSize::Md` unless set.
        size: SwitchSize = SwitchSize::Md,
        ? /// A color scale from the theme, such as `colors.red`, or `None`; without one it uses the foreground and grays.
        color: Color,
    }
    |theme, b| SwitchStyle::of(theme, b.size, b.color)
}

impl SwitchStyle {
    pub(crate) fn of(theme: &Theme, size: SwitchSize, color: Option<Color>) -> Self {
        let color = color.unwrap_or(theme.colors.primary);
        let (width, height) = match size {
            SwitchSize::Sm => (24.0, 14.0),
            SwitchSize::Md => (32.0, 18.0),
            SwitchSize::Lg => (40.0, 22.0),
        };
        Self {
            width,
            height,
            on_fill: color.l6,
            off_fill: super::utils::control_border(theme),
            knob_color: color.foreground,
            focus_ring: theme.focus_ring,
        }
    }
}

/// An on/off switch bound to a `bool`. It draws no text, so give it an
/// [`Switch::aria_label`] unless a [`Field`](super::field::Field) label names it.
/// Disable it with `ui.add_enabled`.
///
/// ```ignore
/// ui.add(Switch::new(&mut dark_mode).aria_label("Dark mode"));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct Switch<'a> {
    on: &'a mut bool,
    style: Option<SwitchStyle>,
    aria_label: Option<String>,
}
impl<'a> Switch<'a> {
    pub fn new(on: &'a mut bool) -> Self {
        Self {
            on,
            style: None,
            aria_label: None,
        }
    }

    /// Defaults to `SwitchStyle::builder().build(ui)` at [`SwitchSize::Md`] in the primary
    /// color.
    pub fn style(mut self, style: SwitchStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Screen-reader name, like `aria-label`, e.g. "Dark mode"; never drawn.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}
impl Widget for Switch<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| SwitchStyle::builder().build(ui));
        draw(ui, self, &style)
    }
}

fn draw(ui: &mut Ui, switch: Switch<'_>, style: &SwitchStyle) -> Response {
    let on = switch.on;
    // A disabled Ui, from `ui.add_enabled(false, ..)` or a parent, fades what it paints.
    let disabled = !ui.is_enabled();
    let size = egui::vec2(style.width, style.height);
    let sense = if disabled {
        Sense::hover()
    } else {
        Sense::click()
    };
    let (rect, mut response) = ui.allocate_exact_size(size, sense);
    // The painter rounds the track to whole pixels but not the knob, so a switch placed
    // half a pixel down, as one centered in a taller row can be, drew its knob off the
    // track's center. Round here so both use the same rect.
    let rect = rect.round_to_pixels(ui.pixels_per_point());

    if super::activation::toggle_requested(ui, &response) && !disabled {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Switch,
            !disabled,
            *on,
            switch.aria_label.as_deref().unwrap_or_default(),
        )
    });

    // Smooth transition animations
    let animation_factor = ui.ctx().animate_bool_with_time(response.id, *on, 0.15);

    let active_rgba = egui::Rgba::from(style.on_fill);
    let inactive_rgba = egui::Rgba::from(style.off_fill);
    let fill_color =
        Color32::from(inactive_rgba * (1.0 - animation_factor) + active_rgba * animation_factor);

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

    let knob_color = style.knob_color;

    // Knob shadow
    if !disabled {
        let shadow_center = knob_center + egui::vec2(0.0, 1.0);
        ui.painter()
            .circle_filled(shadow_center, r, Color32::from_black_alpha(24));
    }

    ui.painter().circle_filled(knob_center, r, knob_color);

    focus::ring(ui, &response, rect, corner_radius, style.focus_ring);
    if disabled {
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

    fn pass(
        ctx: &egui::Context,
        events: Vec<Event>,
        on: &mut bool,
        style: &SwitchStyle,
    ) -> Response {
        let mut out = None;
        ctx.run_ui(
            RawInput {
                events,
                ..Default::default()
            },
            |ui| out = Some(ui.add(Switch::new(on).style(style.clone()))),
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
            ui.add(Switch::new(&mut false).style(SwitchStyle::of(&theme, SwitchSize::Md, None)));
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
        let style = SwitchStyle::of(&theme, SwitchSize::Md, None);
        let mut on = false;
        pass(&ctx, vec![], &mut on, &style).request_focus();
        pass(&ctx, vec![], &mut on, &style);
        pass(&ctx, vec![key(Key::Enter)], &mut on, &style);
        assert!(!on, "Enter is for form submission");
        let r = pass(&ctx, vec![key(Key::Space)], &mut on, &style);
        assert!(on && r.changed());
    }
}
