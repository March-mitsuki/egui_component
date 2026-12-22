//! The smallest chat from ECML: hello.ecml puts the package's components together as
//! they come, and this file binds them to the state.
//!
//! For history, a header or your own parts, see the `chat` example.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;

use egui_component::{ecml, theme::UiTheme};

const GREETING: &str =
    "Hello! Send me a message.\n你好！给我发条消息吧。\nこんにちは！メッセージを送ってください。";

struct Message {
    id: usize,
    mine: bool,
    text: String,
}

struct State {
    messages: Vec<Message>,
    draft: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            messages: vec![Message {
                id: 0,
                mine: false,
                text: GREETING.into(),
            }],
            draft: String::new(),
        }
    }
}

impl State {
    fn send(&mut self) {
        self.messages.push(Message {
            id: self.messages.len(),
            mine: true,
            text: std::mem::take(&mut self.draft),
        });
    }
}

fn view() -> ecml::View<State> {
    ecml::View::<State>::builder()
        .package(egcpkg_message_scroll::package())
        .model("draft", |s| s.draft.clone(), |s, v| s.draft = v)
        .on("send", State::send)
        .list(
            "messages",
            |s| Box::new(s.messages.iter()),
            |s, id| s.messages.iter_mut().find(|m| m.id == *id),
            |m| m.id,
            |m| {
                m.bind("mine", |_, m| m.mine)
                    .bind("text", |_, m| m.text.clone())
            },
        )
        .load(ecml::source!("examples/ecml_chat_hello_world/hello.ecml"))
        .expect("the template is valid")
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap()
}

fn main() -> eframe::Result {
    let mut state = State::default();
    let mut view = view();
    let mut ui_theme = Some(theme());
    eframe::run_ui_native(
        "egcpkg_message_scroll: ECML hello world — edit examples/ecml_chat_hello_world/hello.ecml",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 600.0]),
            ..Default::default()
        },
        move |ui, _frame| {
            // The composer's send button and the button back to the latest are SVG icons.
            egui_extras::install_image_loaders(ui.ctx());
            if let Some(theme) = ui_theme.take() {
                cjk_font::install(ui.ctx());
                egui_component::set_theme(ui.ctx(), theme);
            }
            egui::CentralPanel::default().show(ui, |ui| view.show(ui, &mut state));
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, Pos2, RawInput};

    fn frame(
        ctx: &egui::Context,
        view: &mut ecml::View<State>,
        state: &mut State,
        events: Vec<Event>,
    ) {
        egui_component::set_theme(ctx, theme());
        cjk_font::install(ctx);
        ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(420.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| view.show(ui, state),
        )
        .drop_without_applying_deltas();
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

    #[test]
    fn enter_sends_the_draft_as_my_message() {
        let ctx = egui::Context::default();
        let mut view = view();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![]);
        // Tab focuses the composer: it is the only field.
        frame(&ctx, &mut view, &mut state, vec![key(Key::Tab)]);
        frame(&ctx, &mut view, &mut state, vec![Event::Text("Hi".into())]);
        assert_eq!(state.draft, "Hi");
        frame(&ctx, &mut view, &mut state, vec![key(Key::Enter)]);
        assert_eq!(state.draft, "", "sent and cleared");
        assert_eq!(state.messages.len(), 2);
        assert!(state.messages[1].mine && state.messages[1].text == "Hi");
    }
}
