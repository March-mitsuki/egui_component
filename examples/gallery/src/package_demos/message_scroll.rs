//! A chat: messages in bubbles, a list that follows the latest one, and a composer.
use crate::demos::with_state;
use eframe::egui::{Ui, vec2};
use egcpkg_message_scroll::{
    bubble::{self, Bubble},
    composer::Composer,
    message::{self, Message},
    message_scroll::{self, MessageScroll},
};
use egui_component::components::text::Text;

#[derive(Clone)]
struct State {
    /// Whether each message is the reader's own, and its text.
    messages: Vec<(bool, String)>,
    draft: String,
}
impl Default for State {
    fn default() -> Self {
        let messages = [
            (false, "Hello! Send me a message."),
            (true, "What happens when the list gets long?"),
            (
                false,
                "It follows the latest message while you are at the bottom.",
            ),
            (
                false,
                "Scroll up, and it stays where you read. A button brings you back.",
            ),
        ];
        Self {
            messages: messages
                .map(|(mine, text)| (mine, text.to_owned()))
                .to_vec(),
            draft: String::new(),
        }
    }
}

pub fn preview(ui: &mut Ui) {
    // Keeps the state between frames, as your app would.
    with_state(ui, State::default(), show);
}

fn show(ui: &mut Ui, state: &mut State) {
    // The chat fills the space it is given.
    ui.allocate_ui(vec2(440.0, 340.0), |ui| {
        MessageScroll::new("chat-demo").show(ui, |ui, part| match part {
            message_scroll::Part::Body => {
                for (i, (mine, text)) in state.messages.iter().enumerate() {
                    message(ui, i, *mine, text);
                }
            }
            message_scroll::Part::Footer => {
                let r = Composer::new("composer", &mut state.draft)
                    .hint_text("Message")
                    .show(ui, |_| {});
                if r.sent {
                    let text = std::mem::take(&mut state.draft);
                    state.messages.push((true, text));
                }
            }
            _ => {}
        });
    });
}

fn message(ui: &mut Ui, i: usize, mine: bool, text: &str) {
    Message::new(i).mine(mine).show(ui, |ui, part| {
        if part == message::Part::Content {
            Bubble::new(i).mine(mine).show(ui, |ui, part| {
                if part == bubble::Part::Content {
                    ui.add(Text::new(text));
                }
            });
        }
    });
}
