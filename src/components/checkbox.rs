//! A checkbox, alone or with a clickable text label.
//!
//! Space toggles a focused checkbox; Enter does not (per W3C, Enter belongs to
//! form submission). `indeterminate` is visual only, like HTML: the value stays
//! a `bool`, and clicking an indeterminate checkbox checks it.
use egui::{
    Color32, CornerRadius, Pos2, Rect, Response, Role, Sense, Stroke, StrokeKind, TextWrapMode, Ui,
    Widget, WidgetInfo, pos2, vec2,
};

use super::focus;
use super::text;
use crate::theme::{CheckboxSize, Color, FocusRing, Theme};

/// How a [`Checkbox`] looks.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckboxStyle {
    /// Side length of the box.
    pub icon_width: f32,
    pub corner_radius: CornerRadius,
    /// Fill of a checked or indeterminate box.
    pub checked_fill: Color32,
    /// Border of an unchecked box.
    pub stroke: Stroke,
    /// Check mark and indeterminate dash.
    pub check_color: Color32,
    pub label_style: text::TextStyle,
    /// Space between the box and its label.
    pub icon_spacing: f32,
    pub focus_ring: FocusRing,
}
style_builder! {
    /// The theme's checkbox at `size`, filled with `color` when checked; `None` is the
    /// primary color.
    CheckboxStyle => CheckboxStyleBuilder {
        /// Which size; `CheckboxSize::Md` unless set.
        size: CheckboxSize = CheckboxSize::Md,
        ? /// A color scale from the theme, such as `colors.red`, or `None`; without one it uses the foreground and grays.
        color: Color,
    }
    |theme, b| CheckboxStyle::of(theme, b.size, b.color)
}

impl CheckboxStyle {
    pub(crate) fn of(theme: &Theme, size: CheckboxSize, color: Option<Color>) -> Self {
        let color = color.unwrap_or(theme.colors.primary);
        let (box_size, radius, text_size) = match size {
            CheckboxSize::Sm => (14.0, 3, theme.text_size.sm),
            CheckboxSize::Md => (16.0, 4, theme.text_size.md),
            CheckboxSize::Lg => (20.0, 5, theme.text_size.lg),
        };
        Self {
            icon_width: box_size,
            corner_radius: CornerRadius::same(radius),
            checked_fill: color.l6,
            // Strong enough to show an unchecked box (3:1 on the background).
            stroke: Stroke::new(1.0, theme.colors.gray.l4),
            check_color: color.foreground,
            label_style: text::TextStyle {
                font: crate::font::Font::new(text_size, crate::font::FontWeight::Regular),
                ..text::TextStyle::of(theme, text::TextVariant::Body)
            },
            icon_spacing: 8.0,
            focus_ring: theme.focus_ring,
        }
    }
}

/// A checkbox bound to a `bool`, with an optional label after the box. Box and label
/// are one control: clicking either toggles it, and it is a single Tab stop. Inside a
/// [`Field`](super::field::Field), clicking the field label toggles it. Disable it with
/// `ui.add_enabled`.
///
/// ```ignore
/// ui.add(Checkbox::new(&mut agreed, "I agree"));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct Checkbox<'a> {
    checked: &'a mut bool,
    label: Option<String>,
    style: Option<CheckboxStyle>,
    indeterminate: bool,
    aria_label: Option<String>,
}
impl<'a> Checkbox<'a> {
    pub fn new(checked: &'a mut bool, label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            label: (!label.is_empty()).then_some(label),
            ..Self::without_text(checked)
        }
    }

    /// Only the box, like `egui::Checkbox::without_text`.
    pub fn without_text(checked: &'a mut bool) -> Self {
        Self {
            checked,
            label: None,
            style: None,
            indeterminate: false,
            aria_label: None,
        }
    }

    /// Defaults to `CheckboxStyle::builder().build(ui)` at [`CheckboxSize::Md`] in the primary
    /// color.
    pub fn style(mut self, style: CheckboxStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Show a dash instead of a check mark, e.g. for a partially selected "select all".
    /// Like HTML, it does not change the value; clicking still checks it.
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Name the checkbox for screen readers when it has no label, or the label alone is
    /// unclear, e.g. "Buy milk" for the done box of a todo. Like `aria-label`, it
    /// replaces the label.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
}
impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let style = self
            .style
            .clone()
            .unwrap_or_else(|| CheckboxStyle::builder().build(ui));
        draw(ui, self, &style)
    }
}

fn draw(ui: &mut Ui, options: Checkbox<'_>, style: &CheckboxStyle) -> Response {
    let checked = options.checked;
    let label = options.label.as_deref();
    // A disabled Ui, from `ui.add_enabled(false, ..)` or a parent, dims it.
    let disabled = !ui.is_enabled();
    let galley = label.map(|label| {
        text::rich_text(ui, label, &style.label_style).into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        )
    });
    let text_size = galley.as_ref().map_or(egui::Vec2::ZERO, |g| g.size());
    let width = style.icon_width
        + galley
            .as_ref()
            .map_or(0.0, |_| style.icon_spacing + text_size.x);
    let height = style.icon_width.max(text_size.y);
    let sense = if disabled {
        Sense::hover()
    } else {
        Sense::click()
    };
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), sense);

    if super::activation::toggle_requested(ui, &response) && !disabled {
        *checked = !*checked;
        response.mark_changed();
    }
    let indeterminate = options.indeterminate && !response.changed();
    response.widget_info(|| {
        let mut info = WidgetInfo::selected(
            Role::CheckBox,
            !disabled,
            *checked,
            options.aria_label.as_deref().or(label).unwrap_or_default(),
        );
        if indeterminate {
            info.selected = None;
        }
        info
    });

    let box_rect = Rect::from_min_size(
        pos2(rect.left(), rect.center().y - style.icon_width / 2.0),
        vec2(style.icon_width, style.icon_width),
    );
    paint_box(
        ui,
        &response,
        box_rect,
        *checked,
        indeterminate,
        disabled,
        style,
    );
    if let Some(galley) = galley {
        let pos = pos2(
            box_rect.right() + style.icon_spacing,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(pos, galley, style.label_style.color);
    }

    focus::ring(
        ui,
        &response,
        if label.is_some() { rect } else { box_rect },
        style.corner_radius,
        style.focus_ring,
    );
    if disabled {
        response.on_hover_cursor(egui::CursorIcon::NotAllowed)
    } else {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

fn paint_box(
    ui: &Ui,
    response: &Response,
    rect: Rect,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    style: &CheckboxStyle,
) {
    let on = checked || indeterminate;
    let t = ui.ctx().animate_bool_with_time(response.id, on, 0.12);
    // A disabled Ui already fades what it paints.
    let alpha = 1.0;
    let radius = style.corner_radius;
    let painter = ui.painter();

    let fill = style.checked_fill.gamma_multiply(t * alpha);
    let mut border = style.stroke.color;
    if response.hovered() && !disabled {
        border = style.checked_fill;
    }
    let border = lerp_color(border, style.checked_fill, t).gamma_multiply(alpha);
    painter.rect(
        rect,
        radius,
        fill,
        Stroke::new(style.stroke.width, border),
        StrokeKind::Inside,
    );

    if t <= 0.0 {
        return;
    }
    let mark = Stroke::new(
        (style.icon_width / 8.0).max(1.5),
        style.check_color.gamma_multiply(t * alpha),
    );
    let at = |x: f32, y: f32| -> Pos2 { rect.min + vec2(x, y) * rect.width() };
    if indeterminate {
        painter.line_segment([at(0.27, 0.5), at(0.73, 0.5)], mark);
    } else {
        painter.line(vec![at(0.25, 0.52), at(0.43, 0.70), at(0.76, 0.32)], mark);
    }
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    Color32::from(egui::Rgba::from(a) * (1.0 - t) + egui::Rgba::from(b) * t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{components::field, theme::UiTheme};
    use egui::{Event, Key, Modifiers, PointerButton, RawInput};

    fn theme() -> Theme {
        UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
            .unwrap()
            .light
    }

    fn key(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(pos: Pos2) -> Vec<Vec<Event>> {
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        vec![
            vec![Event::PointerMoved(pos)],
            vec![button(true)],
            vec![button(false)],
            vec![],
            vec![],
        ]
    }

    /// Runs one pass rendering a labeled checkbox, returning its response.
    fn pass(
        ctx: &egui::Context,
        events: Vec<Event>,
        checked: &mut bool,
        style: &(bool, bool),
    ) -> Response {
        let mut out = None;
        ctx.run_ui(
            RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                let (enabled, indeterminate) = *style;
                let checkbox = Checkbox::new(checked, "Accept")
                    .style(CheckboxStyle::of(&theme(), CheckboxSize::Md, None))
                    .indeterminate(indeterminate);
                out = Some(ui.add_enabled(enabled, checkbox))
            },
        )
        .textures_delta
        .clear();
        out.unwrap()
    }

    #[test]
    fn clicking_box_or_label_toggles() {
        let ctx = egui::Context::default();
        let style = (true, false);
        let mut checked = false;
        let r = pass(&ctx, vec![], &mut checked, &style);
        let (box_pos, label_pos) = (
            pos2(r.rect.left() + 4.0, r.rect.center().y),
            pos2(r.rect.right() - 4.0, r.rect.center().y),
        );
        for events in click(box_pos) {
            pass(&ctx, events, &mut checked, &style);
        }
        assert!(checked, "box click checks");
        for events in click(label_pos) {
            pass(&ctx, events, &mut checked, &style);
        }
        assert!(!checked, "label click unchecks");
    }

    #[test]
    fn space_toggles_but_enter_does_not() {
        let ctx = egui::Context::default();
        let style = (true, false);
        let mut checked = false;
        pass(&ctx, vec![], &mut checked, &style).request_focus();
        pass(&ctx, vec![], &mut checked, &style);
        pass(&ctx, vec![key(Key::Enter)], &mut checked, &style);
        assert!(!checked, "Enter is for form submission");
        let r = pass(&ctx, vec![key(Key::Space)], &mut checked, &style);
        assert!(checked && r.changed());
    }

    #[test]
    fn disabled_ignores_input_and_indeterminate_click_checks() {
        let ctx = egui::Context::default();
        let mut checked = false;
        let disabled = (false, false);
        let r = pass(&ctx, vec![], &mut checked, &disabled);
        for events in click(r.rect.center()) {
            pass(&ctx, events, &mut checked, &disabled);
        }
        assert!(!checked);

        let mixed = (true, true);
        let r = pass(&ctx, vec![], &mut checked, &mixed);
        for events in click(r.rect.center()) {
            pass(&ctx, events, &mut checked, &mixed);
        }
        assert!(checked, "clicking an indeterminate checkbox checks it");
    }

    #[test]
    fn field_label_toggles_bare_checkbox() {
        let ctx = egui::Context::default();
        let theme = theme();
        let mut checked = false;
        let mut label_pos = Pos2::ZERO;
        let mut run = |events: Vec<Event>, checked: &mut bool| {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let r = field::Field::new("Subscribe")
                        .style(field::FieldStyle::of(&theme))
                        .show(ui, |ui| {
                            ui.add(Checkbox::without_text(checked).style(CheckboxStyle::of(
                                &theme,
                                CheckboxSize::Md,
                                None,
                            )))
                        });
                    label_pos = pos2(r.response.rect.left() + 10.0, r.response.rect.center().y);
                },
            )
            .textures_delta
            .clear();
            label_pos
        };
        let pos = run(vec![], &mut checked);
        for events in click(pos) {
            run(events, &mut checked);
        }
        assert!(checked);
    }
}
