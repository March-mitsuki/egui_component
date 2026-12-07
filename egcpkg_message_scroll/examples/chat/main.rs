//! A chat built from the egcpkg_message_scroll package, styled after shadcn/ui's message
//! scroll example: the user's messages in bubbles, replies as plain text that streams in,
//! and a composer with an action of its own.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
mod state;

use egui_component::{ecml, icon::lucide, theme::UiTheme};
use state::State;

fn builder() -> ecml::Builder<State> {
    ecml::View::<State>::builder()
        .package(egcpkg_message_scroll::package())
        .model("draft", |s| s.draft.clone(), |s, v| s.draft = v)
        .bind("empty", State::empty)
        .bind("streaming", State::streaming)
        .bind("refresh", |_| lucide::ROTATE_CW)
        .bind("plus", |_| lucide::PLUS)
        .bind("dashed", |_| lucide::MESSAGE_CIRCLE_DASHED)
        .on("send", State::send)
        .on("clear", State::clear)
        .on("load_long", State::load_long)
        .on("load_older", State::load_older)
        .on("attach", |_| {})
        .list(
            "messages",
            |s| Box::new(s.messages.iter()),
            |s, id| s.messages.iter_mut().find(|m| m.id == *id),
            |m| m.id,
            |m| {
                m.bind("mine", |_, m| m.mine)
                    .bind("continued", |_, m| m.continued)
                    .bind("text", |_, m| m.text.clone())
            },
        )
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap()
}

/// The theme matching egui's light or dark mode; the panel takes its background.
fn pick<'t>(ui_theme: &'t UiTheme, ctx: &egui::Context) -> &'t egui_component::theme::Theme {
    let theme = if ctx.global_style().visuals.dark_mode {
        &ui_theme.dark
    } else {
        &ui_theme.light
    };
    ctx.global_style_mut(|style| style.visuals.panel_fill = theme.colors.bg.subtle);
    theme
}

struct App {
    state: State,
    view: ecml::View<State>,
    ui_theme: UiTheme,
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        cjk_font::apply(ui.ctx());
        let theme = pick(&self.ui_theme, ui.ctx());
        if self.state.tick(ui.input(|i| i.time)) {
            ui.ctx().request_repaint();
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(ui.style()).inner_margin(16))
            .show(ui, |ui| {
                self.view.show(ui, theme, &mut self.state);
            });
    }
}

fn main() -> eframe::Result {
    let view = builder()
        .load(ecml::source!("examples/chat/chat.ecml"))
        .expect("initial ECML template must be valid");
    let app = App {
        state: State::default(),
        view,
        ui_theme: theme(),
    };
    eframe::run_native(
        "egcpkg_message_scroll chat — edit examples/chat/chat.ecml or ecml/*.ecml",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 600.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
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
        let theme = theme();
        let time = ctx.input(|i| i.time) + 1.0 / 60.0;
        state.tick(time);
        cjk_font::apply(ctx);
        ctx.run_ui(
            RawInput {
                events,
                time: Some(time),
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(420.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| view.show(ui, &theme.light, state),
        )
        .drop_without_applying_deltas();
    }

    fn view() -> ecml::View<State> {
        builder()
            .load(ecml::source!("examples/chat/chat.ecml"))
            .expect("the template loads")
    }

    #[test]
    fn enter_in_the_composer_sends_and_the_reply_streams_in() {
        let ctx = egui::Context::default();
        let mut view = view();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![]);
        // Focus the composer with Tab, past the header's button.
        for _ in 0..2 {
            frame(
                &ctx,
                &mut view,
                &mut state,
                vec![Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
            );
        }
        frame(
            &ctx,
            &mut view,
            &mut state,
            vec![Event::Text("Hello".into())],
        );
        assert_eq!(state.draft, "Hello");
        frame(
            &ctx,
            &mut view,
            &mut state,
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert_eq!(state.draft, "", "sent and cleared");
        assert_eq!(state.messages.len(), 2);
        assert!(state.messages[0].mine && state.messages[0].text == "Hello");
        for _ in 0..600 {
            frame(&ctx, &mut view, &mut state, vec![]);
        }
        assert!(!state.streaming() && !state.messages[1].text.is_empty());
    }

    #[test]
    fn the_chat_response_takes_scroll_to_bottom() {
        let ctx = egui::Context::default();
        let mut view = view();
        let mut state = State::default();
        state.load_long();
        for _ in 0..3 {
            frame(&ctx, &mut view, &mut state, vec![]);
        }
        let id = view.response("chat").expect("the list's response").id;
        assert!(egcpkg_message_scroll::message_scroll::at_bottom(&ctx, id));
        let wheel = |dy| {
            vec![
                Event::PointerMoved(Pos2::new(200.0, 300.0)),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, dy),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Default::default(),
                },
            ]
        };
        frame(&ctx, &mut view, &mut state, wheel(600.0));
        for _ in 0..30 {
            frame(&ctx, &mut view, &mut state, vec![]);
        }
        assert!(!egcpkg_message_scroll::message_scroll::at_bottom(&ctx, id));
        egcpkg_message_scroll::message_scroll::scroll_to_bottom(&ctx, id);
        let mut landed = vec![];
        for _ in 0..10 {
            frame(&ctx, &mut view, &mut state, vec![]);
            landed.push(egcpkg_message_scroll::message_scroll::at_bottom(&ctx, id));
        }
        assert!(
            landed[2..].iter().all(|&b| b),
            "lands, and stays: {landed:?}"
        );
        assert_eq!(
            view.response("chat").unwrap().id,
            id,
            "the same every frame"
        );
    }
}
