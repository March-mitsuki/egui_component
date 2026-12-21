//! A themed swatch with an HSV color plane and HEX/RGB(A) editors.
use crate::{
    components::{button, text, text_edit},
    theme::{ButtonSize, ButtonVariant, FocusRing, TextEditSize, TextEditVariant, Theme},
};
use egui::{
    Color32, ColorImage, CornerRadius, Id, Pos2, Rect, Response, Sense, Stroke, StrokeKind,
    TextureHandle, TextureOptions, Ui, Widget, epaint::RectShape,
};
/// How a [`ColorPicker`]'s swatch and popup frame look. The editor inside the popup
/// follows the theme.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorPickerStyle {
    pub width: f32,
    pub height: f32,
    pub stroke: Stroke,
    pub corner_radius: CornerRadius,
    pub focus_ring: FocusRing,
    pub popup_frame: egui::Frame,
}
style_builder! {
    /// The theme's color picker: a swatch the size of a medium button.
    ColorPickerStyle => ColorPickerStyleBuilder {
    }
    |theme, b| ColorPickerStyle::of(theme)
}

impl ColorPickerStyle {
    pub(crate) fn of(theme: &Theme) -> Self {
        Self {
            width: theme.button.md.min_height,
            height: theme.button.md.min_height,
            stroke: Stroke::new(1.0_f32, super::utils::control_border(theme)),
            corner_radius: theme.corner_radius.lg.into(),
            focus_ring: theme.focus_ring,
            popup_frame: popup_frame(theme),
        }
    }
}
/// The input responsible for a validation error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorField {
    Hex,
    Red,
    Green,
    Blue,
    Alpha,
}

/// Structured validation errors; applications supply localized messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ColorInputError {
    Empty { field: ColorField },
    InvalidHexLength { digits: usize },
    InvalidHexDigit,
    InvalidNumber { field: ColorField },
    OutOfRange { field: ColorField },
}

/// Parse RGB, RGBA, RRGGBB or RRGGBBAA, with optional `#` and surrounding whitespace.
/// Channels are straight (not premultiplied) sRGBA bytes, including at zero alpha.
pub fn hex_to_rgba(hex: &str) -> Result<[u8; 4], ColorInputError> {
    let hex = hex.trim();
    let digits = hex.strip_prefix('#').unwrap_or(hex);
    if digits.is_empty() {
        return Err(ColorInputError::Empty {
            field: ColorField::Hex,
        });
    }
    let len = digits.chars().count();
    if !matches!(len, 3 | 4 | 6 | 8) {
        return Err(ColorInputError::InvalidHexLength { digits: len });
    }
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(ColorInputError::InvalidHexDigit);
    }
    let nibble = |b: u8| (b as char).to_digit(16).unwrap() as u8;
    let mut rgba = [255; 4];
    if len <= 4 {
        for (out, b) in rgba.iter_mut().zip(digits.bytes()) {
            *out = nibble(b) * 17;
        }
    } else {
        for (out, pair) in rgba
            .iter_mut()
            .zip(digits.as_bytes().as_chunks::<2>().0.iter())
        {
            *out = nibble(pair[0]) * 16 + nibble(pair[1]);
        }
    }
    Ok(rgba)
}

/// Format straight sRGBA bytes as lowercase `#rrggbbaa`, without precision loss.
pub fn rgba_to_hex([r, g, b, a]: [u8; 4]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
}

/// What the editor allows and says.
#[derive(Default)]
struct Config<'a> {
    alpha: bool,
    error_message: Option<&'a dyn Fn(&ColorInputError) -> String>,
    aria_labels: AriaLabels,
}

/// A swatch bound to a color that opens an editor with an HSV plane and HEX/RGB(A)
/// fields. Incomplete HEX edits persist without changing the color; valid edits update
/// it immediately; Enter or focus loss normalizes a field and reveals validation
/// errors. Disable it with `ui.add_enabled`.
///
/// ```ignore
/// ui.add(ColorPicker::new(&mut color).id_salt("brand").alpha(true));
/// ```
#[must_use = "add it with `ui.add(..)`"]
pub struct ColorPicker<'a> {
    color: &'a mut Color32,
    id_salt: egui::IdSalt,
    style: Option<ColorPickerStyle>,
    config: Config<'a>,
}
impl<'a> ColorPicker<'a> {
    pub fn new(color: &'a mut Color32) -> Self {
        Self {
            color,
            id_salt: egui::IdSalt::new("color_picker"),
            style: None,
            config: Config::default(),
        }
    }

    /// Tells color pickers in the same `Ui` apart. Defaults to `"color_picker"`.
    pub fn id_salt(mut self, id_salt: impl egui::AsIdSalt) -> Self {
        self.id_salt = egui::IdSalt::new(id_salt);
        self
    }

    /// Defaults to `ColorPickerStyle::builder().build(ui)`.
    pub fn style(mut self, style: ColorPickerStyle) -> Self {
        self.style = Some(style);
        self
    }

    /// Edit and show the alpha channel. Defaults to `false`.
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.config.alpha = alpha;
        self
    }

    /// Text for an invalid committed input. Without it only an error outline shows.
    /// Borrowed for this frame; never stored in egui state.
    pub fn error_message(mut self, error_message: &'a dyn Fn(&ColorInputError) -> String) -> Self {
        self.config.error_message = Some(error_message);
        self
    }

    /// Screen-reader names of the editor's sliders. Defaults to English.
    pub fn aria_labels(mut self, aria_labels: AriaLabels) -> Self {
        self.config.aria_labels = aria_labels;
        self
    }

    /// The popup's id, for `egui::Popup::is_id_open` and the like.
    pub fn popup_id(ui: &Ui, id_salt: impl egui::AsIdSalt) -> Id {
        ui.make_persistent_id(egui::IdSalt::new(id_salt))
    }
}

/// Screen-reader names of the popup's sliders, like `aria-label`; never shown.
/// Defaults to English.
#[derive(Clone, Debug, PartialEq)]
pub struct AriaLabels {
    /// The saturation/brightness plane.
    pub plane: String,
    /// Prefixes of the plane's spoken value, read as "{saturation} 40%, {brightness} 80%".
    pub saturation: String,
    pub brightness: String,
    pub hue: String,
    pub alpha: String,
}
impl Default for AriaLabels {
    fn default() -> Self {
        Self {
            plane: "Saturation and brightness".into(),
            saturation: "Saturation".into(),
            brightness: "brightness".into(),
            hue: "Hue".into(),
            alpha: "Alpha".into(),
        }
    }
}

#[derive(Clone)]
struct Editor {
    source: Color32,
    alpha: bool,
    rgba: [u8; 4],
    hsv: egui::ecolor::Hsva,
    hex_mode: bool,
    drafts: [String; 4],
    errors: [Option<ColorInputError>; 4],
}
impl Editor {
    fn new(source: Color32, alpha: bool) -> Self {
        let rgba = source.to_srgba_unmultiplied();
        let mut state = Self {
            source,
            alpha,
            rgba,
            hsv: egui::ecolor::Hsva::from_srgba_unmultiplied(rgba),
            hex_mode: true,
            drafts: Default::default(),
            errors: Default::default(),
        };
        state.refresh();
        state
    }
    fn refresh(&mut self) {
        self.errors = Default::default();
        self.drafts = if self.hex_mode {
            let mut hex = rgba_to_hex(self.rgba);
            if !self.alpha {
                hex.truncate(7);
            }
            [hex, String::new(), String::new(), String::new()]
        } else {
            [
                self.rgba[0].to_string(),
                self.rgba[1].to_string(),
                self.rgba[2].to_string(),
                format!("{:.3}", self.rgba[3] as f32 / 255.0),
            ]
        };
    }
    fn set_rgba(&mut self, mut rgba: [u8; 4]) {
        if !self.alpha {
            rgba[3] = 255;
        }
        self.rgba = rgba;
        let mut hsv = egui::ecolor::Hsva::from_srgba_unmultiplied(rgba);
        if hsv.s == 0.0 {
            hsv.h = self.hsv.h;
        }
        if hsv.v == 0.0 {
            hsv.s = self.hsv.s;
        }
        self.hsv = hsv;
    }
    fn commit(&mut self, index: usize) -> bool {
        let result = if self.hex_mode {
            hex_to_rgba(&self.drafts[0])
        } else {
            parse_channel(&self.drafts[index], index).map(|value| {
                let mut rgba = self.rgba;
                rgba[index] = value;
                rgba
            })
        };
        match result {
            Ok(rgba) => {
                self.set_rgba(rgba);
                // Normalize this field only: preserve other invalid drafts.
                let drafts = self.drafts.clone();
                let errors = self.errors.clone();
                self.refresh();
                for i in 0..4 {
                    if i != index {
                        self.drafts[i] = drafts[i].clone();
                        self.errors[i] = errors[i].clone();
                    }
                }
                true
            }
            Err(error) => {
                self.errors[index] = Some(error);
                false
            }
        }
    }
}
fn parse_channel(input: &str, index: usize) -> Result<u8, ColorInputError> {
    let field = [
        ColorField::Red,
        ColorField::Green,
        ColorField::Blue,
        ColorField::Alpha,
    ][index];
    let input = input.trim();
    if input.is_empty() {
        return Err(ColorInputError::Empty { field });
    }
    let value: f64 = input
        .parse()
        .map_err(|_| ColorInputError::InvalidNumber { field })?;
    if !value.is_finite() {
        return Err(ColorInputError::InvalidNumber { field });
    }
    let max = if index == 3 { 1.0 } else { 255.0 };
    if !(0.0..=max).contains(&value) {
        return Err(ColorInputError::OutOfRange { field });
    }
    if index != 3 && value.fract() != 0.0 {
        return Err(ColorInputError::InvalidNumber { field });
    }
    Ok((value * if index == 3 { 255.0 } else { 1.0 }).round() as u8)
}

// Tessellated gradients avoid texture allocation and preserve the exact HSV plane.
fn gradient(ui: &Ui, rect: Rect, columns: usize, rows: usize, color: impl Fn(f32, f32) -> Color32) {
    let mut mesh = egui::epaint::Mesh::default();
    for y in 0..=rows {
        for x in 0..=columns {
            let u = x as f32 / columns as f32;
            let v = y as f32 / rows as f32;
            mesh.colored_vertex(
                egui::pos2(egui::lerp(rect.x_range(), u), egui::lerp(rect.y_range(), v)),
                color(u, v),
            );
        }
    }
    for y in 0..rows {
        for x in 0..columns {
            let a = (y * (columns + 1) + x) as u32;
            let b = a + columns as u32 + 1;
            mesh.add_triangle(a, a + 1, b);
            mesh.add_triangle(a + 1, b + 1, b);
        }
    }
    ui.painter().add(mesh);
}
fn handle(ui: &Ui, position: Pos2) {
    ui.painter().circle_stroke(
        position,
        6.0,
        Stroke::new(3.0, Color32::from_black_alpha(90)),
    );
    ui.painter()
        .circle_stroke(position, 5.0, Stroke::new(2.0, Color32::WHITE));
}
/// Arrow-key steps for a focused color control: 1% per press, 10% with Shift.
/// `x` grows with Right, `y` with Up.
fn arrow_steps(ui: &Ui, response: &egui::Response) -> egui::Vec2 {
    super::focus::lock_arrows(ui, response);
    if !response.has_focus() {
        return egui::Vec2::ZERO;
    }
    ui.input_mut(|input| {
        let mut step = egui::Vec2::ZERO;
        // Shift first: `consume_key` with no modifiers also matches Shift.
        for (modifiers, amount) in [(egui::Modifiers::SHIFT, 0.1), (egui::Modifiers::NONE, 0.01)] {
            for (key, delta) in [
                (egui::Key::ArrowRight, egui::vec2(amount, 0.0)),
                (egui::Key::ArrowLeft, egui::vec2(-amount, 0.0)),
                (egui::Key::ArrowUp, egui::vec2(0.0, amount)),
                (egui::Key::ArrowDown, egui::vec2(0.0, -amount)),
            ] {
                while input.consume_key(modifiers, key) {
                    step += delta;
                }
            }
        }
        step
    })
}
fn picker_ui(ui: &mut Ui, state: &mut Editor, theme: &Theme, options: &Config<'_>) -> bool {
    ui.set_width(280.0);
    let mut changed = false;
    let (plane, response) =
        ui.allocate_exact_size(egui::vec2(280.0, 170.0), Sense::click_and_drag());
    if let Some(pos) = response.interact_pointer_pos() {
        state.hsv.s = ((pos.x - plane.left()) / plane.width()).clamp(0.0, 1.0);
        state.hsv.v = (1.0 - (pos.y - plane.top()) / plane.height()).clamp(0.0, 1.0);
        changed = true;
    }
    // Left/Right adjust saturation, Up/Down brightness.
    let step = arrow_steps(ui, &response);
    if step != egui::Vec2::ZERO {
        state.hsv.s = (state.hsv.s + step.x).clamp(0.0, 1.0);
        state.hsv.v = (state.hsv.v + step.y).clamp(0.0, 1.0);
        changed = true;
    }
    let (s, v) = (state.hsv.s, state.hsv.v);
    response.widget_info(|| {
        let mut info = egui::WidgetInfo::labeled(
            egui::Role::Slider,
            ui.is_enabled(),
            &options.aria_labels.plane,
        );
        info.current_text_value = Some(format!(
            "{} {:.0}%, {} {:.0}%",
            options.aria_labels.saturation,
            s * 100.0,
            options.aria_labels.brightness,
            v * 100.0
        ));
        info
    });
    gradient(ui, plane, 24, 24, |s, y| {
        egui::ecolor::Hsva::new(state.hsv.h, s, 1.0 - y, 1.0).into()
    });
    handle(
        ui,
        egui::pos2(
            plane.left() + state.hsv.s * plane.width(),
            plane.bottom() - state.hsv.v * plane.height(),
        ),
    );
    super::focus::ring(ui, &response, plane, CornerRadius::ZERO, theme.focus_ring);
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let (preview, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), Sense::hover());
        paint_checkerboard(ui, preview, CornerRadius::same(8), 16.0, theme);
        ui.painter().rect_filled(
            preview,
            8,
            Color32::from_rgba_unmultiplied(
                state.rgba[0],
                state.rgba[1],
                state.rgba[2],
                state.rgba[3],
            ),
        );
        ui.vertical(|ui| {
            for alpha in [false, true]
                .into_iter()
                .take(if state.alpha { 2 } else { 1 })
            {
                let (rect, response) =
                    ui.allocate_exact_size(egui::vec2(224.0, 18.0), Sense::click_and_drag());
                let channel = if alpha {
                    &mut state.hsv.a
                } else {
                    &mut state.hsv.h
                };
                if let Some(pos) = response.interact_pointer_pos() {
                    *channel = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                    changed = true;
                }
                let step = arrow_steps(ui, &response);
                if step != egui::Vec2::ZERO {
                    *channel = (*channel + step.x + step.y).clamp(0.0, 1.0);
                    changed = true;
                }
                // Hue in degrees, alpha in percent, like the text inputs.
                let (label, value, max) = if alpha {
                    (&options.aria_labels.alpha, *channel as f64 * 100.0, 100.0)
                } else {
                    (&options.aria_labels.hue, *channel as f64 * 360.0, 360.0)
                };
                response.widget_info(|| egui::WidgetInfo::slider(ui.is_enabled(), value, label));
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_min_numeric_value(0.0);
                    node.set_max_numeric_value(max);
                });
                if alpha {
                    paint_checkerboard(ui, rect, CornerRadius::ZERO, 16.0, theme);
                    gradient(ui, rect, 32, 1, |x, _| {
                        egui::ecolor::Hsva { a: x, ..state.hsv }.into()
                    });
                } else {
                    gradient(ui, rect, 36, 1, |x, _| {
                        egui::ecolor::Hsva::new(x, 1.0, 1.0, 1.0).into()
                    });
                }
                handle(
                    ui,
                    egui::pos2(
                        rect.left() + if alpha { state.hsv.a } else { state.hsv.h } * rect.width(),
                        rect.center().y,
                    ),
                );
                super::focus::ring(ui, &response, rect, CornerRadius::ZERO, theme.focus_ring);
            }
        });
    });
    if changed {
        if !state.alpha {
            state.hsv.a = 1.0;
        }
        state.rgba = state.hsv.to_srgba_unmultiplied();
        state.refresh();
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        let label = if state.hex_mode {
            "HEX"
        } else if state.alpha {
            "RGBA"
        } else {
            "RGB"
        };
        let style = button::ButtonStyle::of(theme, ButtonVariant::Ghost, None, ButtonSize::Sm);
        if ui.add(button::Button::new(label).style(style)).clicked() {
            state.hex_mode = !state.hex_mode;
            state.refresh();
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let count = if state.hex_mode {
                    1
                } else if state.alpha {
                    4
                } else {
                    3
                };
                let width = (ui.available_width()
                    - ui.spacing().item_spacing.x * (count - 1) as f32)
                    / count as f32;
                for i in 0..count {
                    ui.push_id(i, |ui| {
                        let style = text_edit::TextEditStyle {
                            inner_margin: egui::Margin::symmetric(5, 0),
                            width: Some(width),
                            ..text_edit::TextEditStyle::of(
                                theme,
                                TextEditVariant::Outline,
                                None,
                                TextEditSize::Sm,
                            )
                        };
                        let response = ui.add(
                            text_edit::TextEdit::singleline(&mut state.drafts[i]).style(style),
                        );
                        let response = response.on_hover_text(if state.hex_mode {
                            "HEX"
                        } else {
                            ["R (0–255)", "G (0–255)", "B (0–255)", "A (0–1)"][i]
                        });
                        if response.changed() {
                            // Update valid input immediately, but leave the user's spelling
                            // and caret untouched until the edit is committed.
                            let drafts = state.drafts.clone();
                            changed |= state.commit(i);
                            state.drafts = drafts;
                            state.errors[i] = None;
                        }
                        if response.lost_focus()
                            || (response.has_focus()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter)))
                        {
                            changed |= state.commit(i);
                        }
                        if state.errors[i].is_some() {
                            ui.painter().rect_stroke(
                                response.rect,
                                theme.corner_radius.xs,
                                Stroke::new(1.0, theme.colors.red.normal()),
                                StrokeKind::Inside,
                            );
                        }
                    });
                }
            });
            if let (Some(error), Some(message)) =
                (state.errors.iter().flatten().next(), options.error_message)
            {
                ui.add(text::Text::new(message(error)).style(text::TextStyle {
                    color: theme.colors.red.normal(),
                    font: crate::font::Font::new(11.0, crate::font::FontWeight::Regular),
                    ..text::TextStyle::of(theme, text::TextVariant::Body)
                }));
            }
        });
    });
    if changed {
        ui.ctx().request_repaint();
    }
    changed
}

fn paint_checkerboard(ui: &Ui, rect: Rect, radius: CornerRadius, short_side: f32, theme: &Theme) {
    let colors = [theme.colors.bg.base, theme.colors.gray.l2];
    let key = Id::unique("egui_component_color_picker_checkerboard").with(colors);
    let ctx = ui.ctx();
    let cached = ctx.data(|data| data.get_temp::<TextureHandle>(key));
    let texture = match cached {
        Some(texture) => texture,
        _ => {
            let [light, dark] = colors;
            let texture = ctx.load_texture(
                "egui_component_color_picker_checkerboard",
                ColorImage::new([2, 2], vec![light, dark, dark, light]),
                TextureOptions::NEAREST_REPEAT,
            );
            ctx.data_mut(|data| data.insert_temp(key, texture.clone()));
            texture
        }
    };

    // Each repeat contains two square cells, each a quarter of the short side.
    let repeats = rect.size() / (short_side / 2.0);
    let uv = Rect::from_min_size(Pos2::ZERO, repeats);
    ui.painter()
        .add(RectShape::filled(rect, radius, Color32::WHITE).with_texture(texture.id(), uv));
}

impl Widget for ColorPicker<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let ColorPicker {
            color,
            id_salt,
            style,
            config,
        } = self;
        let style = style.unwrap_or_else(|| ColorPickerStyle::builder().build(ui));
        let id = ui.make_persistent_id(id_salt);
        let before = *color;
        let (rect, mut response) =
            ui.allocate_exact_size(egui::vec2(style.width, style.height), Sense::click());
        let short_side = rect.width().min(rect.height());
        let radius = style.corner_radius.at_most((short_side / 2.0) as u8);
        if short_side > 0.0 && ui.is_rect_visible(rect) {
            if color.a() < 255 {
                crate::theme::with_current(ui, |theme| {
                    paint_checkerboard(ui, rect, radius, short_side, theme)
                });
            }
            // A disabled Ui's painter already fades.
            ui.painter()
                .rect(rect, radius, *color, style.stroke, StrokeKind::Inside);
        }
        super::focus::ring(ui, &response, rect, radius, style.focus_ring);
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::ColorWell, ui.is_enabled(), color.to_hex())
        });
        ui.ctx().accesskit_node_builder(response.id, |node| {
            node.set_has_popup(egui::accesskit::HasPopup::Dialog);
        });
        egui::Popup::menu(&response)
            .id(id)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .frame(style.popup_frame)
            .show(|ui| {
                // Sliders and fields, not menu items: a non-modal dialog,
                // as `aria-haspopup="dialog"` on the trigger says.
                let popup = super::utils::area_node(ui, &[egui::UiKind::Menu]);
                ui.ctx().accesskit_node_builder(popup, |node| {
                    node.set_role(egui::Role::Dialog);
                });
                let key = id.with("editor");
                let mut state = ui
                    .data_mut(|data| data.get_temp::<Editor>(key))
                    .filter(|state| state.source == *color && state.alpha == config.alpha)
                    .unwrap_or_else(|| Editor::new(*color, config.alpha));
                let theme = crate::theme::current(ui);
                if picker_ui(ui, &mut state, &theme, &config) {
                    let [r, g, b, a] = state.rgba;
                    *color = Color32::from_rgba_unmultiplied(r, g, b, a);
                    state.source = *color;
                }
                ui.data_mut(|data| data.insert_temp(key, state));
            });
        if *color != before {
            response.mark_changed();
        }
        response
    }
}
fn popup_frame(theme: &Theme) -> egui::Frame {
    egui::Frame::new()
        .fill(theme.colors.bg.base)
        .stroke(Stroke::new(1.0_f32, super::utils::surface_border(theme)))
        .corner_radius(theme.corner_radius.lg)
        .shadow(super::utils::popover_shadow())
        .inner_margin(12)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_formats_are_lossless_and_accept_optional_hash() {
        for (input, expected) in [
            (" abc ", [170, 187, 204, 255]),
            ("#abcd", [170, 187, 204, 221]),
            ("89B4FA", [137, 180, 250, 255]),
            ("#12345600", [18, 52, 86, 0]),
            ("12345601", [18, 52, 86, 1]),
        ] {
            assert_eq!(hex_to_rgba(input), Ok(expected));
            assert_eq!(hex_to_rgba(&rgba_to_hex(expected)), Ok(expected));
        }
        for alpha in 0..=255 {
            let rgba = [137, 180, 250, alpha];
            assert_eq!(hex_to_rgba(&rgba_to_hex(rgba)), Ok(rgba));
        }
    }

    #[test]
    fn invalid_inputs_have_structured_errors() {
        assert_eq!(
            hex_to_rgba("#"),
            Err(ColorInputError::Empty {
                field: ColorField::Hex
            })
        );
        assert_eq!(
            hex_to_rgba("12"),
            Err(ColorInputError::InvalidHexLength { digits: 2 })
        );
        for input in ["#ggg", "##abc", "颜色啊"] {
            assert_eq!(hex_to_rgba(input), Err(ColorInputError::InvalidHexDigit));
        }
        assert_eq!(
            parse_channel("256", 0),
            Err(ColorInputError::OutOfRange {
                field: ColorField::Red
            })
        );
        assert_eq!(
            parse_channel("1.5", 0),
            Err(ColorInputError::InvalidNumber {
                field: ColorField::Red
            })
        );
        assert_eq!(
            parse_channel("NaN", 3),
            Err(ColorInputError::InvalidNumber {
                field: ColorField::Alpha
            })
        );
        assert_eq!(parse_channel("0.5", 3), Ok(128));
        assert_eq!(
            parse_channel("1.1", 3),
            Err(ColorInputError::OutOfRange {
                field: ColorField::Alpha
            })
        );
    }

    #[test]
    fn drafts_preserve_color_and_other_invalid_fields() {
        let mut editor = Editor::new(Color32::RED, true);
        editor.drafts[0] = "#oops".into();
        assert!(!editor.commit(0));
        assert_eq!(editor.rgba, [255, 0, 0, 255]);
        assert_eq!(editor.drafts[0], "#oops");
        editor.drafts[0] = "12345600".into();
        assert!(editor.commit(0));
        assert_eq!(editor.drafts[0], "#12345600");
        assert_eq!(editor.rgba, [18, 52, 86, 0]);
        editor.hex_mode = false;
        editor.refresh();
        editor.drafts[0] = "999".into();
        assert!(!editor.commit(0));
        editor.drafts[1] = "100".into();
        assert!(editor.commit(1));
        assert_eq!(editor.drafts[0], "999");
        assert!(editor.errors[0].is_some());
        assert_eq!(editor.rgba, [18, 100, 86, 0]);
    }

    #[test]
    fn black_and_gray_keep_hue_and_opaque_edits_remove_alpha() {
        let mut editor = Editor::new(Color32::BLUE, false);
        let hue = editor.hsv.h;
        editor.set_rgba([0, 0, 0, 0]);
        assert_eq!(editor.hsv.h, hue);
        assert_eq!(editor.hsv.s, 1.0);
        assert_eq!(editor.rgba[3], 255);
        editor.set_rgba([128, 128, 128, 0]);
        assert_eq!(editor.hsv.h, hue);
    }

    #[test]
    fn both_modes_fit_popup_and_localize_errors() {
        let ctx = egui::Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let calls = std::cell::Cell::new(0);
        let message = |error: &ColorInputError| {
            assert_eq!(*error, ColorInputError::InvalidHexDigit);
            calls.set(calls.get() + 1);
            "This is a localized error message that should wrap inside the color picker.".to_owned()
        };
        for alpha in [false, true] {
            for hex_mode in [false, true] {
                let mut state = Editor::new(Color32::BLUE, alpha);
                state.hex_mode = hex_mode;
                state.refresh();
                if hex_mode {
                    state.errors[0] = Some(ColorInputError::InvalidHexDigit);
                }
                ctx.run_ui(egui::RawInput::default(), |ui| {
                    let response = ui
                        .scope(|ui| {
                            assert!(!picker_ui(
                                ui,
                                &mut state,
                                &theme.dark,
                                &Config {
                                    error_message: Some(&message),
                                    ..Default::default()
                                }
                            ));
                        })
                        .response;
                    assert!(response.rect.width() <= 281.0, "{:?}", response.rect);
                })
                .textures_delta
                .clear();
            }
        }
        assert!(calls.get() >= 2);
    }

    #[test]
    fn plane_and_bars_are_keyboard_sliders() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let mut state = Editor::new(Color32::from_rgb(128, 64, 64), true);
        let (s, v, h) = (state.hsv.s, state.hsv.v, state.hsv.h);
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let mut run = |events: Vec<egui::Event>| {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    picker_ui(ui, &mut state, &theme.light, &Config::default());
                },
            );
            output.textures_delta.clear();
            output.platform_output.accesskit_update.unwrap().nodes
        };
        run(vec![]);
        // Tab reaches the plane first; arrows adjust it and keep focus there.
        run(vec![key(egui::Key::Tab, egui::Modifiers::NONE)]);
        let plane = ctx.memory(|m| m.focused());
        run(vec![key(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        run(vec![key(egui::Key::ArrowUp, egui::Modifiers::SHIFT)]);
        assert_eq!(ctx.memory(|m| m.focused()), plane);
        run(vec![key(egui::Key::Tab, egui::Modifiers::NONE)]);
        let nodes = run(vec![key(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        assert!((state.hsv.s - (s + 0.01)).abs() < 1e-4);
        assert!((state.hsv.v - (v + 0.1).min(1.0)).abs() < 1e-4);
        assert!((state.hsv.h - (h + 0.01)).abs() < 1e-4);
        let mut sliders: Vec<_> = nodes
            .iter()
            .filter(|(_, n)| n.role() == egui::Role::Slider)
            .filter_map(|(_, n)| n.label())
            .collect();
        sliders.sort_unstable();
        assert_eq!(sliders, ["Alpha", "Hue", "Saturation and brightness"]);
    }

    #[test]
    fn popup_preserves_unedited_alpha_and_global_visuals() {
        let ctx = egui::Context::default();
        let theme =
            crate::theme::UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
                .unwrap();
        let original = Color32::from_rgba_unmultiplied(107, 101, 245, 123);
        let mut color = original;
        let visuals = ctx.global_style().visuals.clone();
        let mut popup = Id::NULL;
        let mut run = |events| {
            let mut rect = egui::Rect::NOTHING;
            ctx.run_ui(
                egui::RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    rect = ui
                        .add(
                            ColorPicker::new(&mut color)
                                .id_salt("color")
                                .style(ColorPickerStyle::of(&theme.dark))
                                .alpha(true),
                        )
                        .rect;
                    popup = ColorPicker::popup_id(ui, "color");
                },
            )
            .textures_delta
            .clear();
            assert_eq!(color, original);
            assert_eq!(ctx.global_style().visuals, visuals);
            rect
        };
        let pos = run(vec![]).center();
        for pressed in [true, false] {
            run(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]);
        }
        run(vec![]);
        assert!(egui::Popup::is_id_open(&ctx, popup));
    }
}
