//! The smallest chat from Rust: a message list with the composer below it, from the
//! package's own parts as they come. Runs without the `ecml` feature.
//!
//! For a long chat, put the messages in a `virtual_list`, and to replace a part, such as
//! the bubble or the button back to the latest message, see `rust_chat`.
#[path = "shared/cjk_font.rs"]
mod cjk_font;

use egcpkg_message_scroll::{bubble, composer, message, message_scroll};
use egui::Ui;
use egui_component::{
    components::text,
    theme::{Theme, UiTheme},
};

const GREETING: &str =
    "Hello! Send me a message.\n你好！给我发条消息吧。\nこんにちは！メッセージを送ってください。";

struct State {
    /// Whether each message is the reader's own, and its text.
    messages: Vec<(bool, String)>,
    draft: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            messages: vec![(false, GREETING.into())],
            draft: String::new(),
        }
    }
}

fn show(ui: &mut Ui, theme: &Theme, state: &mut State) {
    message_scroll::render(
        ui,
        "chat",
        message_scroll::Style::new(theme),
        message_scroll::Options::default(),
        |ui, part| match part {
            message_scroll::Part::Body => {
                for (i, (mine, message)) in state.messages.iter().enumerate() {
                    let options = message::Options::default().mine(*mine);
                    message::render(ui, i, message::Style::new(theme), options, |ui, part| {
                        if part == message::Part::Content {
                            let options = bubble::Options::default().mine(*mine);
                            bubble::render(
                                ui,
                                i,
                                bubble::Style::new(theme),
                                options,
                                |ui, part| {
                                    if part == bubble::Part::Content {
                                        text::render(
                                            ui,
                                            message,
                                            text::Style::new(theme),
                                            Default::default(),
                                        );
                                    }
                                },
                            );
                        }
                    });
                }
            }
            message_scroll::Part::Footer => {
                let options = composer::Options::default().placeholder("Message");
                let r = composer::render(
                    ui,
                    "composer",
                    &mut state.draft,
                    composer::Style::new(theme),
                    options,
                    |_| {},
                );
                if r.sent {
                    let message = std::mem::take(&mut state.draft);
                    state.messages.push((true, message));
                }
            }
            _ => {}
        },
    );
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap()
}

fn main() -> eframe::Result {
    let mut state = State::default();
    let ui_theme = theme();
    eframe::run_ui_native(
        "egcpkg_message_scroll: hello world",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 600.0]),
            ..Default::default()
        },
        move |ui, _frame| {
            cjk_font::apply(ui.ctx());
            // The composer's send button and the button back to the latest are SVG icons.
            egui_extras::install_image_loaders(ui.ctx());
            let theme = if ui.visuals().dark_mode {
                &ui_theme.dark
            } else {
                &ui_theme.light
            };
            egui::CentralPanel::default().show(ui, |ui| show(ui, theme, &mut state));
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, Pos2, RawInput};

    fn frame(ctx: &egui::Context, state: &mut State, events: Vec<Event>) {
        let theme = theme();
        cjk_font::apply(ctx);
        ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(420.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| show(ui, &theme.light, state),
        )
        .drop_without_applying_deltas();
    }

    #[test]
    fn enter_sends_the_draft_as_my_message() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        frame(&ctx, &mut state, vec![]);
        // Tab focuses the composer: it is the only field.
        let tab = Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame(&ctx, &mut state, vec![tab]);
        frame(&ctx, &mut state, vec![Event::Text("Hi".into())]);
        assert_eq!(state.draft, "Hi");
        let enter = Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame(&ctx, &mut state, vec![enter]);
        assert_eq!(state.draft, "", "sent and cleared");
        assert_eq!(state.messages.len(), 2);
        assert_eq!(state.messages[1], (true, "Hi".into()));
    }
}
