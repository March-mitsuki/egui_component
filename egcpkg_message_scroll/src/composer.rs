//! A text field for writing messages: it grows with its text up to a few rows, then
//! scrolls; below it, the caller's own actions on the left and the send button on the
//! right.
//!
//! - Enter sends, and Shift+Enter starts a new line.
//! - Enter that ends an input method's composition, such as picking a word in a
//!   Chinese or Japanese IME, only ends the composition.
//! - Nothing is sent while the text is blank or the composer is disabled, as with
//!   `ui.add_enabled_ui(false, ..)`.
//!
//! Sending leaves the text as it is: read it, then clear it.
use egui::{
    Color32, CornerRadius, Event, Frame, Key, KeyboardShortcut, Margin, Modifiers, Stroke, Ui,
};
use egui_component::{
    components::icon_button::{IconButton, IconButtonStyle},
    font,
};

/// How a [`Composer`] looks.
#[derive(Clone, Debug)]
pub struct ComposerStyle {
    pub fill: Color32,
    pub stroke: Stroke,
    /// The stroke while the text field has focus.
    pub focus_stroke: Stroke,
    pub corner_radius: CornerRadius,
    pub inner_margin: Margin,
    /// The text's font, hint included; the theme's medium size, `Regular` weight.
    pub font: font::Font,
    pub text_color: Color32,
    pub hint_text_color: Color32,
    /// It grows up to this many rows, then scrolls.
    pub max_rows: usize,
    /// Between the text and the row of actions.
    pub item_spacing: f32,
    pub send: IconButtonStyle,
    pub send_icon: egui::ImageSource<'static>,
}
impl ComposerStyle {
    /// Starts a [`ComposerStyleBuilder`]; its `build(ui)` gives the theme's `ComposerStyle`, light or dark as `ui` is.
    pub fn builder() -> ComposerStyleBuilder {
        ComposerStyleBuilder::default()
    }
}

/// From the theme `ui` draws with: a round solid send button.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct ComposerStyleBuilder {
    font_family: Option<std::borrow::Cow<'static, str>>,
}

impl ComposerStyleBuilder {
    /// The font to draw with, as `egui_component::font::set_default` names one; the
    /// default fonts unless set.
    pub fn font_family(mut self, font_family: impl Into<std::borrow::Cow<'static, str>>) -> Self {
        self.font_family = Some(font_family.into());
        self
    }

    /// The `ComposerStyle` from the theme set with `egui_component::set_theme`, light or dark as `ui` is.
    pub fn build(self, ui: &Ui) -> ComposerStyle {
        let theme = egui_component::theme::current(ui);
        let mut send = IconButtonStyle::builder().build(ui);
        send.corner_radius = CornerRadius::same(u8::MAX);
        send.icon_size = 16.0;
        ComposerStyle {
            fill: theme.colors.bg.subtle,
            stroke: Stroke::new(1.0, theme.colors.bg.accent),
            focus_stroke: Stroke::new(1.0, theme.colors.gray.l2),
            corner_radius: CornerRadius::same((theme.corner_radius.xl * 1.5) as u8),
            inner_margin: Margin::same(12),
            font: font::Font {
                family: self.font_family,
                ..font::Font::new(theme.text_size.md, font::FontWeight::Regular)
            },
            text_color: theme.colors.fg.base,
            hint_text_color: theme.colors.gray.l5,
            max_rows: 6,
            item_spacing: 8.0,
            send,
            send_icon: egui::include_image!("../assets/arrow_up.svg"),
        }
    }
}

/// What a [`Composer`] did this frame.
pub struct ComposerResponse {
    /// The text field's.
    pub response: egui::Response,
    /// Enter or the send button sent the text this frame.
    pub sent: bool,
}

/// A text field for writing messages, editing `text`, across the width of `ui`.
///
/// ```ignore
/// let r = Composer::new("composer", &mut draft)
///     .hint_text("Message")
///     .show(ui, |ui| { ui.add(IconButton::new(attach_icon, "Attach")); });
/// if r.sent {
///     send(std::mem::take(&mut draft));
/// }
/// ```
pub struct Composer<'a> {
    id_salt: egui::IdSalt,
    text: &'a mut String,
    style: Option<ComposerStyle>,
    placeholder: String,
    send_label: String,
}
impl<'a> Composer<'a> {
    pub fn new(id_salt: impl egui::AsIdSalt, text: &'a mut String) -> Self {
        Self {
            id_salt: egui::IdSalt::new(("egcpkg_composer", id_salt)),
            text,
            style: None,
            placeholder: String::new(),
            send_label: "Send".to_owned(),
        }
    }
    /// The look; from the theme when not set.
    pub fn style(mut self, style: ComposerStyle) -> Self {
        self.style = Some(style);
        self
    }
    /// Shown while the text is empty.
    pub fn hint_text(mut self, hint_text: impl Into<String>) -> Self {
        self.placeholder = hint_text.into();
        self
    }
    /// The send button's accessible name; `Send` by default.
    pub fn send_label(mut self, label: impl Into<String>) -> Self {
        self.send_label = label.into();
        self
    }

    /// Draws the composer. `actions` draws on the left of the row below the text, such
    /// as a button to attach a file.
    pub fn show(self, ui: &mut Ui, actions: impl FnOnce(&mut Ui)) -> ComposerResponse {
        let Self {
            id_salt,
            text,
            style,
            placeholder,
            send_label,
        } = self;
        let style = style.unwrap_or_else(|| ComposerStyle::builder().build(ui));
        let id = ui.make_persistent_id(id_salt);
        let editor_id = id.with("editor");
        let enabled = ui.is_enabled();
        let enter = enter_pressed(ui, id) && ui.memory(|m| m.has_focus(editor_id));
        let font = style.font.font_id(ui.ctx());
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
            .inner_margin(style.inner_margin)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = style.item_spacing;
                let editor = ui
                    .add_enabled_ui(enabled, |ui| {
                        let visuals = ui.visuals_mut();
                        visuals.text_cursor.stroke = Stroke::new(2.0, style.text_color);
                        visuals.weak_text_color = Some(style.hint_text_color);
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
                                            egui::RichText::new(placeholder)
                                                .font(font.clone())
                                                .color(style.hint_text_color),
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
                            ui.add(
                                IconButton::new(style.send_icon.clone(), send_label)
                                    .style(style.send),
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
        ComposerResponse {
            response: editor,
            sent,
        }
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
