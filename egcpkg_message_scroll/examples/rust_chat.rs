//! egcpkg_message_scroll from Rust alone, with two parts of the caller's own: a bubble in
//! the primary color, and a "Latest" button in place of the built-in one. Replies are
//! Markdown, drawn with `egui_component::markdown`. Runs without the `ecml` feature.
#[path = "shared/cjk_font.rs"]
mod cjk_font;
#[path = "chat/state.rs"]
mod state;

use std::{cell::RefCell, collections::HashMap};

use egcpkg_message_scroll::{composer, message, message_scroll};
use egui::Ui;
use egui_component::{
    components::{avatar, button, icon_button, text, virtual_list},
    icon::lucide,
    markdown,
    theme::{Theme, UiTheme},
};
use state::{Message, State};

/// Replies parsed as Markdown, by message id, with the text each was parsed from: a
/// reply is parsed again only when its text changes, as it does while streaming.
#[derive(Default)]
struct Docs(RefCell<HashMap<u64, (String, Option<markdown::Doc>)>>);

fn show(ui: &mut Ui, theme: &Theme, state: &mut State, docs: &Docs) {
    let mut send = false;
    let r = message_scroll::render(
        ui,
        "chat",
        message_scroll::Style::new(theme),
        // The caller draws the button back to the latest message, as Part::Jump.
        message_scroll::Options::default().jump_button(false),
        |ui, part| match part {
            message_scroll::Part::Header => header(ui, theme, state),
            message_scroll::Part::Body => messages(ui, theme, state, docs),
            message_scroll::Part::Footer => {
                egui::Frame::new().inner_margin(16).show(ui, |ui| {
                    let streaming = state.streaming();
                    let r = composer::render(
                        ui,
                        "composer",
                        &mut state.draft,
                        composer::Style::new(theme),
                        composer::Options::default()
                            .placeholder("Send a message...")
                            .disabled(streaming),
                        |ui| {
                            let mut plus = icon_button::Style::new_outline_md(theme);
                            plus.corner_radius = egui::CornerRadius::same(u8::MAX);
                            icon_button::render(ui, lucide::PLUS, "Attach", plus);
                        },
                    );
                    send = r.sent;
                });
            }
            message_scroll::Part::Jump(id) => {
                let style = button::Style::new_solid_sm(theme)
                    .icon_right(button::ButtonIcon::Some(lucide::ARROW_DOWN));
                if button::render(ui, "Latest", style, Default::default()).clicked() {
                    message_scroll::scroll_to_bottom(ui.ctx(), id);
                }
            }
        },
    );
    if send {
        state.send();
    }
    if r.reached_top {
        state.load_older();
    }
}

fn header(ui: &mut Ui, theme: &Theme, state: &mut State) {
    egui::Frame::new().inner_margin(20).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                text::render(
                    ui,
                    "New Chat",
                    text::Style::new(theme).size(16.0),
                    Default::default(),
                );
                text::render(
                    ui,
                    "How can I help you today?",
                    text::Style::new(theme).color(theme.colors.gray.l5),
                    Default::default(),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut style = icon_button::Style::new_outline_md(theme);
                style.corner_radius = egui::CornerRadius::same(u8::MAX);
                if icon_button::render(ui, lucide::ROTATE_CW, "New chat", style).clicked() {
                    state.clear();
                }
                if state.empty()
                    && button::render(
                        ui,
                        "10,000 messages",
                        button::Style::new_ghost_sm(theme),
                        Default::default(),
                    )
                    .clicked()
                {
                    state.load_long();
                }
            });
        });
    });
    egui_component::components::separator::render(ui, 1.0);
}

fn messages(ui: &mut Ui, theme: &Theme, state: &State, docs: &Docs) {
    if state.empty() {
        ui.add_space(72.0);
        ui.vertical_centered(|ui| {
            text::render(
                ui,
                "Good morning!",
                text::Style::new(theme).size(20.0),
                Default::default(),
            );
        });
        return;
    }
    virtual_list::render(
        ui,
        "messages",
        virtual_list::Options::default().estimated_height(48.0),
        state.messages.iter(),
        |m| m.id,
        |ui, m| {
            let options = message::Options::default()
                .mine(m.mine)
                .continued(m.continued)
                .avatar(!m.mine);
            message::render(ui, m.id, message::Style::new(theme), options, |ui, part| {
                if part == message::Part::Avatar {
                    let style = avatar::Style::new_md(theme);
                    avatar::render(ui, "", "Assistant", style, Default::default());
                }
                if part != message::Part::Content {
                    return;
                }
                if m.mine {
                    my_bubble(ui, theme, &m.text);
                } else {
                    reply(ui, theme, docs, m);
                }
            });
        },
    );
}

/// A reply, drawn as Markdown; text that does not parse is shown as it is.
fn reply(ui: &mut Ui, theme: &Theme, docs: &Docs, m: &Message) {
    let mut docs = docs.0.borrow_mut();
    let (text, doc) = docs.entry(m.id).or_default();
    if doc.is_none() || *text != m.text {
        *text = m.text.clone();
        *doc = markdown::Doc::parse(&m.text, Default::default()).ok();
    }
    match doc {
        Some(doc) => {
            let style = markdown::Style::new(theme);
            markdown::render(ui, m.id, doc, style, Default::default(), |_, _, _| false);
        }
        None => {
            text::render(ui, &m.text, text::Style::new(theme), Default::default());
        }
    }
}

/// A bubble of the caller's own, in place of `bubble::render`: the message lays it out
/// the same way.
fn my_bubble(ui: &mut Ui, theme: &Theme, message: &str) {
    let width = ui.available_width() * 0.75;
    egui::Frame::new()
        .fill(theme.colors.primary.normal())
        .corner_radius(16)
        .inner_margin(egui::Margin::symmetric(14, 8))
        .show(ui, |ui| {
            ui.set_max_width(width);
            text::render(
                ui,
                message,
                text::Style::new(theme).color(theme.colors.primary.foreground),
                Default::default(),
            );
        });
}

fn main() -> eframe::Result {
    let mut state = State::default();
    let docs = Docs::default();
    let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap();
    eframe::run_ui_native(
        "egcpkg_message_scroll from Rust",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 600.0]),
            ..Default::default()
        },
        move |ui, _frame| {
            cjk_font::apply(ui.ctx());
            egui_extras::install_image_loaders(ui.ctx());
            let theme = if ui.visuals().dark_mode {
                &ui_theme.dark
            } else {
                &ui_theme.light
            };
            ui.ctx()
                .global_style_mut(|style| style.visuals.panel_fill = theme.colors.bg.base);
            if state.tick(ui.input(|i| i.time)) {
                ui.ctx().request_repaint();
            }
            egui::CentralPanel::default().show(ui, |ui| show(ui, theme, &mut state, &docs));
        },
    )
}
