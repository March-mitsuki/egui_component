//! egcpkg_message_scroll from Rust alone, with two parts of the caller's own: a bubble in
//! the primary color, and a "Latest" button in place of the built-in one. Replies are
//! Markdown, drawn with `egui_component::markdown`. Runs without the `ecml` feature.
#[path = "shared/cjk_font.rs"]
mod cjk_font;
#[path = "chat/state.rs"]
mod state;

use egui_component::font::{Font, FontWeight};
use std::{cell::RefCell, collections::HashMap};

use egcpkg_message_scroll::{
    composer::Composer,
    message,
    message_scroll::{self, MessageScroll},
};
use egui::Ui;
use egui_component::{
    components::{
        avatar::Avatar,
        button::{Button, ButtonStyle},
        icon_button::{IconButton, IconButtonStyle},
        separator::Separator,
        text::{Text, TextStyle},
        virtual_list::VirtualList,
    },
    icon::lucide,
    markdown,
    theme::{ButtonSize, ButtonVariant, UiTheme},
};
use state::{Message, State};

/// Replies parsed as Markdown, by message id, with the text each was parsed from: a
/// reply is parsed again only when its text changes, as it does while streaming.
#[derive(Default)]
struct Docs(RefCell<HashMap<u64, (String, Option<markdown::Doc>)>>);

fn show(ui: &mut Ui, state: &mut State, docs: &Docs) {
    let mut send = false;
    let r = MessageScroll::new("chat")
        // The caller draws the button back to the latest message, as Part::Jump.
        .jump_button(false)
        .show(ui, |ui, part| match part {
            message_scroll::Part::Header => header(ui, state),
            message_scroll::Part::Body => messages(ui, state, docs),
            message_scroll::Part::Footer => {
                egui::Frame::new().inner_margin(16).show(ui, |ui| {
                    let streaming = state.streaming();
                    let r = ui
                        .add_enabled_ui(!streaming, |ui| {
                            Composer::new("composer", &mut state.draft)
                                .hint_text("Send a message...")
                                .show(ui, |ui| {
                                    ui.add(
                                        IconButton::new(lucide::PLUS, "Attach").style(round(ui)),
                                    );
                                })
                        })
                        .inner;
                    send = r.sent;
                });
            }
            message_scroll::Part::Jump(id) => {
                let style = ButtonStyle::builder().size(ButtonSize::Sm).build(ui);
                let latest = Button::new("Latest")
                    .style(style)
                    .icon_right(lucide::ARROW_DOWN);
                if ui.add(latest).clicked() {
                    message_scroll::scroll_to_bottom(ui.ctx(), id);
                }
            }
        });
    if send {
        state.send();
    }
    if r.reached_top {
        state.load_older();
    }
}

/// A round outline icon button.
fn round(ui: &Ui) -> IconButtonStyle {
    let mut style = IconButtonStyle::builder()
        .variant(ButtonVariant::Outline)
        .build(ui);
    style.corner_radius = egui::CornerRadius::same(u8::MAX);
    style
}

fn header(ui: &mut Ui, state: &mut State) {
    let muted = egui_component::theme::current(ui).colors.gray.l5;
    egui::Frame::new().inner_margin(20).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                let title = TextStyle {
                    font: Font::new(16.0, FontWeight::Regular),
                    ..TextStyle::builder().build(ui)
                };
                ui.add(Text::new("New Chat").style(title));
                let subtitle = TextStyle {
                    color: muted,
                    ..TextStyle::builder().build(ui)
                };
                ui.add(Text::new("How can I help you today?").style(subtitle));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(IconButton::new(lucide::ROTATE_CW, "New chat").style(round(ui)))
                    .clicked()
                {
                    state.clear();
                }
                let ghost = ButtonStyle::builder()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .build(ui);
                if state.empty()
                    && ui
                        .add(Button::new("10,000 messages").style(ghost))
                        .clicked()
                {
                    state.load_long();
                }
            });
        });
    });
    ui.add(Separator::new());
}

fn messages(ui: &mut Ui, state: &State, docs: &Docs) {
    if state.empty() {
        ui.add_space(72.0);
        ui.vertical_centered(|ui| {
            let style = TextStyle {
                font: Font::new(20.0, FontWeight::Regular),
                ..TextStyle::builder().build(ui)
            };
            ui.add(Text::new("Good morning!").style(style));
        });
        return;
    }
    VirtualList::new("messages").estimated_height(48.0).show(
        ui,
        state.messages.iter(),
        |m| m.id,
        |ui, m| {
            message::Message::new(m.id)
                .mine(m.mine)
                .continued(m.continued)
                .avatar(!m.mine)
                .show(ui, |ui, part| {
                    if part == message::Part::Avatar {
                        ui.add(Avatar::new("Assistant"));
                    }
                    if part != message::Part::Content {
                        return;
                    }
                    if m.mine {
                        my_bubble(ui, &m.text);
                    } else {
                        reply(ui, docs, m);
                    }
                });
        },
    );
}

/// A reply, drawn as Markdown; text that does not parse is shown as it is.
fn reply(ui: &mut Ui, docs: &Docs, m: &Message) {
    let mut docs = docs.0.borrow_mut();
    let (text, doc) = docs.entry(m.id).or_default();
    if doc.is_none() || *text != m.text {
        *text = m.text.clone();
        *doc = markdown::Doc::parse(&m.text, Default::default()).ok();
    }
    match doc {
        Some(doc) => {
            markdown::Markdown::new(m.id, doc).show(ui);
        }
        None => {
            ui.add(Text::new(&m.text));
        }
    }
}

/// A bubble of the caller's own, in place of `bubble::Bubble`: the message lays it out
/// the same way.
fn my_bubble(ui: &mut Ui, message: &str) {
    let theme = egui_component::theme::current(ui);
    let width = ui.available_width() * 0.75;
    egui::Frame::new()
        .fill(theme.colors.primary.normal())
        .corner_radius(16)
        .inner_margin(egui::Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_max_width(width);
            let style = TextStyle {
                color: theme.colors.primary.foreground,
                ..TextStyle::builder().build(ui)
            };
            ui.add(Text::new(message).style(style));
        });
}

fn main() -> eframe::Result {
    let mut state = State::default();
    let docs = Docs::default();
    let mut ui_theme = Some(UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap());
    eframe::run_ui_native(
        "egcpkg_message_scroll from Rust",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 600.0]),
            ..Default::default()
        },
        move |ui, _frame| {
            egui_extras::install_image_loaders(ui.ctx());
            if let Some(theme) = ui_theme.take() {
                cjk_font::install(ui.ctx());
                egui_component::set_theme(ui.ctx(), theme);
            }
            let page = egui_component::theme::current(ui).colors.bg.base;
            ui.ctx()
                .global_style_mut(|style| style.visuals.panel_fill = page);
            if state.tick(ui.input(|i| i.time)) {
                ui.ctx().request_repaint();
            }
            egui::CentralPanel::default().show(ui, |ui| show(ui, &mut state, &docs));
        },
    )
}
