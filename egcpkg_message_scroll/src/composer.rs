//! A text field for writing messages: it grows with its text up to a few rows, then
//! scrolls; below it, the caller's own actions on the left and the send button on the
//! right.
//!
//! - Enter sends, and Shift+Enter starts a new line.
//! - Enter that ends an input method's composition, such as picking a word in a
//!   Chinese or Japanese IME, only ends the composition.
//! - Nothing is sent while the text is blank or the composer is disabled.
//!
//! Sending leaves the text as it is: read it, then clear it.
use egui::{
    Color32, CornerRadius, Event, Frame, Key, KeyboardShortcut, Margin, Modifiers, Stroke, Ui,
};
use egui_component::{components::icon_button, consts::FONT_MANAGER, theme::Theme};

#[derive(Clone)]
pub struct Style {
    pub fill: Color32,
    pub stroke: Stroke,
    /// The stroke while the text field has focus.
    pub focus_stroke: Stroke,
    pub corner_radius: CornerRadius,
    pub padding: Margin,
    pub text_size: f32,
    pub text_color: Color32,
    pub placeholder_color: Color32,
    /// It grows up to this many rows, then scrolls.
    pub max_rows: usize,
    /// Between the text and the row of actions.
    pub gap: f32,
    pub send: icon_button::Style,
    pub send_icon: egui::ImageSource<'static>,
}
impl Style {
    pub fn new(theme: &Theme) -> Self {
        let mut send = icon_button::Style::new_solid_md(theme);
        send.corner_radius = CornerRadius::same(u8::MAX);
        send.icon_size = 16.0;
        Self {
            fill: theme.colors.bg.subtle,
            stroke: Stroke::new(1.0, theme.colors.bg.accent),
            focus_stroke: Stroke::new(1.0, theme.colors.gray.l2),
            corner_radius: CornerRadius::same((theme.corner_radius.xl * 1.5) as u8),
            padding: Margin::same(12),
            text_size: theme.text_size.md,
            text_color: theme.colors.fg.base,
            placeholder_color: theme.colors.gray.l5,
            max_rows: 6,
            gap: 8.0,
            send,
            send_icon: egui::include_image!("../assets/arrow_up.svg"),
        }
    }
    pub fn fill(mut self, fill: Color32, stroke: Stroke) -> Self {
        self.fill = fill;
        self.stroke = stroke;
        self
    }
    pub fn corner_radius(mut self, corner_radius: CornerRadius) -> Self {
        self.corner_radius = corner_radius;
        self
    }
    pub fn padding(mut self, padding: Margin) -> Self {
        self.padding = padding;
        self
    }
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = rows;
        self
    }
    pub fn send(mut self, send: icon_button::Style) -> Self {
        self.send = send;
        self
    }
    pub fn send_icon(mut self, icon: egui::ImageSource<'static>) -> Self {
        self.send_icon = icon;
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Options<'a> {
    pub placeholder: &'a str,
    pub disabled: bool,
    /// The send button's accessible name.
    pub send_label: &'a str,
}
impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            placeholder: "",
            disabled: false,
            send_label: "Send",
        }
    }
}
impl<'a> Options<'a> {
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn send_label(mut self, label: &'a str) -> Self {
        self.send_label = label;
        self
    }
}

pub struct Response {
    /// The text field's.
    pub response: egui::Response,
    /// Enter or the send button sent the text this frame.
    pub sent: bool,
}

/// Draws the composer across the width of `ui`, editing `text`. `actions` draws on the
/// left of the row below the text, such as a button to attach a file.
pub fn render(
    ui: &mut Ui,
    id_salt: impl egui::AsIdSalt,
    text: &mut String,
    style: Style,
    options: Options<'_>,
    actions: impl FnOnce(&mut Ui),
) -> Response {
    let id = ui.make_persistent_id(("egcpkg_composer", &id_salt));
    let editor_id = id.with("editor");
    let enabled = ui.is_enabled() && !options.disabled;
    let enter = enter_pressed(ui, id) && ui.memory(|m| m.has_focus(editor_id));
    let font = egui::FontId::new(
        style.text_size,
        FONT_MANAGER.default_egui_font_family(ui.ctx()),
    );
    let row_height = ui.fonts_mut(|f| f.row_height(&font));
    let focused = ui.memory(|m| m.has_focus(editor_id));
    let mut send_clicked = false;
    // Clicks on the frame around the text focus it, as on a textarea. Registered before
    // what is drawn in the frame, so that stays on top. Not focusable itself: Tab goes
    // straight to the editor.
    let last_rect = ui.data(|d| d.get_temp::<egui::Rect>(id.with("rect")));
    let background = ui.interact(
        last_rect.unwrap_or(egui::Rect::NOTHING),
        id.with("background"),
        egui::Sense::CLICK,
    );
    let framed = Frame::new()
        .fill(style.fill)
        .stroke(if focused {
            style.focus_stroke
        } else {
            style.stroke
        })
        .corner_radius(style.corner_radius)
        .inner_margin(style.padding)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = style.gap;
            let editor = ui
                .add_enabled_ui(enabled, |ui| {
                    let visuals = ui.visuals_mut();
                    visuals.text_cursor.stroke = Stroke::new(2.0, style.text_color);
                    visuals.weak_text_color = Some(style.placeholder_color);
                    egui::ScrollArea::vertical()
                        .id_salt(id.with("scroll"))
                        .max_height(row_height * style.max_rows.max(1) as f32)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(text)
                                    .id(editor_id)
                                    .frame(Frame::NONE)
                                    .font(font.clone())
                                    .text_color(style.text_color)
                                    .hint_text(
                                        egui::RichText::new(options.placeholder)
                                            .font(font.clone())
                                            .color(style.placeholder_color),
                                    )
                                    .desired_rows(1)
                                    .desired_width(ui.available_width())
                                    // Enter sends; Shift+Enter is the new line.
                                    .return_key(KeyboardShortcut::new(
                                        Modifiers::SHIFT,
                                        Key::Enter,
                                    )),
                            )
                        })
                        .inner
                })
                .inner;
            ui.horizontal(|ui| {
                actions(ui);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let can_send = enabled && !text.trim().is_empty();
                    let send = ui.add_enabled_ui(can_send, |ui| {
                        icon_button::render(
                            ui,
                            style.send_icon.clone(),
                            options.send_label,
                            style.send.clone(),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                    });
                    send_clicked = send.inner.clicked();
                });
            });
            editor
        });
    let editor = framed.inner;
    ui.data_mut(|d| d.insert_temp(id.with("rect"), framed.response.rect));
    if enabled && background.clicked() {
        editor.request_focus();
    }
    let sent = enabled && !text.trim().is_empty() && (enter || send_clicked);
    if sent {
        editor.request_focus();
    }
    Response {
        response: editor,
        sent,
    }
}

/// Whether Enter without Shift was pressed this frame, outside an input method's
/// composition. The composition is followed through the IME events, by `id`: egui keeps
/// its own to itself.
fn enter_pressed(ui: &Ui, id: egui::Id) -> bool {
    let key = id.with("composing");
    let mut composing = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    let mut enter = false;
    ui.input(|i| {
        let ime = i.events.iter().any(|e| matches!(e, Event::Ime(_)));
        for event in &i.events {
            match event {
                Event::Ime(egui::ImeEvent::Preedit { text, .. }) => composing = !text.is_empty(),
                Event::Ime(egui::ImeEvent::Commit(_)) => composing = false,
                Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    modifiers,
                    ..
                } if !modifiers.shift && !modifiers.alt && !modifiers.command => {
                    // An Enter in the frame of an IME event ends the composition.
                    enter |= !composing && !ime;
                }
                _ => {}
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(key, composing));
    enter
}
