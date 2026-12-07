#[path = "../examples/shared/cjk_font.rs"]
mod cjk_font;
use crate::{composer, message, message_scroll};
use egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Ui, vec2};
use egui_component::theme::{Theme, UiTheme};
use std::cell::Cell;

fn theme() -> Theme {
    UiTheme::from_json_bytes(include_bytes!("../examples/theme.json"))
        .unwrap()
        .light
}

const SCREEN: egui::Vec2 = egui::Vec2::new(400.0, 300.0);

fn frame(ctx: &Context, events: Vec<Event>, run: impl FnMut(&mut Ui)) {
    let time = ctx.input(|i| i.time) + 1.0 / 60.0;
    cjk_font::apply(ctx);
    ctx.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            time: Some(time),
            events,
            ..Default::default()
        },
        run,
    )
    .drop_without_applying_deltas();
}

fn enter(shift: bool) -> Event {
    Event::Key {
        key: Key::Enter,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: if shift {
            Modifiers::SHIFT
        } else {
            Modifiers::NONE
        },
    }
}

/// Runs a frame of a composer editing `text`, focused; returns whether it sent.
fn compose(ctx: &Context, text: &mut String, events: Vec<Event>) -> bool {
    let theme = theme();
    let mut sent = false;
    frame(ctx, events, |ui| {
        let r = composer::render(
            ui,
            "composer",
            text,
            composer::Style::new(&theme),
            Default::default(),
            |_| {},
        );
        r.response.request_focus();
        sent = r.sent;
    });
    sent
}

#[test]
fn enter_sends_and_shift_enter_starts_a_new_line() {
    let ctx = Context::default();
    let mut text = String::new();
    compose(&ctx, &mut text, vec![]);
    assert!(
        !compose(&ctx, &mut text, vec![enter(false)]),
        "blank is not sent"
    );
    compose(&ctx, &mut text, vec![Event::Text("hi".into())]);
    assert!(!compose(&ctx, &mut text, vec![enter(true)]));
    assert_eq!(text, "hi\n");
    assert!(compose(&ctx, &mut text, vec![enter(false)]));
    assert_eq!(text, "hi\n", "sending leaves the text to the caller");
}

#[test]
fn tab_goes_straight_to_the_editor() {
    let ctx = Context::default();
    let theme = theme();
    let mut text = String::new();
    let mut editor = None;
    for events in [
        vec![],
        vec![],
        vec![Event::Key {
            key: Key::Tab,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    ] {
        frame(&ctx, events, |ui| {
            let r = composer::render(
                ui,
                "composer",
                &mut text,
                composer::Style::new(&theme),
                Default::default(),
                |_| {},
            );
            editor = Some(r.response.id);
        });
    }
    assert_eq!(ctx.memory(|m| m.focused()), editor);
}

#[test]
fn enter_that_ends_an_ime_composition_does_not_send() {
    let ctx = Context::default();
    let mut text = String::new();
    compose(&ctx, &mut text, vec![]);
    let preedit = |t: &str| {
        Event::Ime(egui::ImeEvent::Preedit {
            text: t.into(),
            active_range_chars: None,
        })
    };
    assert!(!compose(&ctx, &mut text, vec![preedit("に")]));
    // Enter while composing, in a frame of its own.
    assert!(!compose(&ctx, &mut text, vec![enter(false)]));
    // Enter in the frame that commits.
    assert!(!compose(
        &ctx,
        &mut text,
        vec![
            Event::Ime(egui::ImeEvent::Commit("日本".into())),
            enter(false)
        ]
    ));
    assert_eq!(text, "日本");
    assert!(
        compose(&ctx, &mut text, vec![enter(false)]),
        "composition over"
    );
}

/// Runs a frame of a message scroll over `rows` rows 30 high.
struct Chat {
    ctx: Context,
    id: Cell<Option<egui::Id>>,
    jump_button: bool,
    asked_jump: Cell<bool>,
}
impl Chat {
    fn new(jump_button: bool) -> Self {
        Self {
            ctx: Context::default(),
            id: Cell::default(),
            jump_button,
            asked_jump: Cell::default(),
        }
    }
    fn frame(&self, rows: u32, events: Vec<Event>) -> message_scroll::Response {
        let theme = theme();
        let mut out = None;
        self.asked_jump.set(false);
        frame(&self.ctx, events, |ui| {
            let options = message_scroll::Options::default().jump_button(self.jump_button);
            let r = message_scroll::render(
                ui,
                "chat",
                message_scroll::Style::new(&theme),
                options,
                |ui, part| match part {
                    message_scroll::Part::Body => {
                        for _ in 0..rows {
                            ui.allocate_exact_size(vec2(100.0, 30.0), egui::Sense::hover());
                        }
                    }
                    message_scroll::Part::Jump(_) => self.asked_jump.set(true),
                    _ => {}
                },
            );
            if let Some(id) = self.id.get() {
                assert_eq!(id, r.response.id, "the id is the same every frame");
            }
            self.id.set(Some(r.response.id));
            out = Some(r);
        });
        out.unwrap()
    }
    fn wheel(&self, rows: u32, dy: f32) -> message_scroll::Response {
        self.frame(
            rows,
            vec![
                Event::PointerMoved(Pos2::new(200.0, 150.0)),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, dy),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Default::default(),
                },
            ],
        )
    }
}

#[test]
fn the_top_is_reported_once_each_time_it_is_reached() {
    let chat = Chat::new(true);
    let first = chat.frame(100, vec![]);
    assert!(first.at_bottom && !first.reached_top, "opens at the bottom");
    let mut reached = 0;
    for _ in 0..20 {
        reached += u32::from(chat.wheel(100, 1000.0).reached_top);
    }
    for _ in 0..5 {
        reached += u32::from(chat.frame(100, vec![]).reached_top);
    }
    assert_eq!(reached, 1);
    // Away from the top and back.
    for _ in 0..3 {
        chat.wheel(100, -200.0);
    }
    let mut again = 0;
    for _ in 0..10 {
        again += u32::from(chat.wheel(100, 1000.0).reached_top);
    }
    assert_eq!(again, 1);
}

#[test]
fn a_list_shorter_than_its_view_reaches_the_top_when_it_opens() {
    let chat = Chat::new(true);
    assert!(chat.frame(2, vec![]).reached_top);
    assert!(!chat.frame(2, vec![]).reached_top);
}

#[test]
fn scrolled_up_it_offers_the_way_back_and_takes_it() {
    let chat = Chat::new(false);
    chat.frame(100, vec![]);
    assert!(!chat.asked_jump.get(), "at the bottom, no button");
    for _ in 0..5 {
        chat.wheel(100, 300.0);
    }
    // egui eases a wheel's scroll over a few frames.
    for _ in 0..30 {
        chat.frame(100, vec![]);
    }
    let id = chat.id.get().unwrap();
    assert!(!message_scroll::at_bottom(&chat.ctx, id));
    assert!(chat.asked_jump.get(), "the caller's button is asked for");
    message_scroll::scroll_to_bottom(&chat.ctx, id);
    chat.frame(100, vec![]);
    let r = chat.frame(100, vec![]);
    assert!(r.at_bottom && message_scroll::at_bottom(&chat.ctx, id));
    // Rows added below are followed.
    assert!(chat.frame(101, vec![]).at_bottom);
}

#[test]
fn a_message_is_mirrored_for_mine_and_keeps_the_avatar_column_when_continued() {
    let ctx = Context::default();
    let theme = theme();
    let style = message::Style::new(&theme);
    let column = style.avatar_width + style.gap;
    let mut content = [Rect::NOTHING; 3];
    let mut avatars = 0;
    let mut area = Rect::NOTHING;
    for _ in 0..3 {
        avatars = 0;
        frame(&ctx, vec![], |ui| {
            area = ui.available_rect_before_wrap();
            for (k, options) in [
                message::Options::default().avatar(true),
                message::Options::default().avatar(true).continued(true),
                message::Options::default().avatar(true).mine(true),
            ]
            .into_iter()
            .enumerate()
            {
                message::render(ui, k, style.clone(), options, |ui, part| match part {
                    message::Part::Avatar => {
                        avatars += 1;
                        ui.allocate_exact_size(vec2(32.0, 32.0), egui::Sense::hover());
                    }
                    message::Part::Content => {
                        content[k] = ui
                            .allocate_exact_size(vec2(120.0, 20.0), egui::Sense::hover())
                            .0;
                    }
                    _ => {}
                });
            }
        });
    }
    assert_eq!(avatars, 2, "a continued message draws no avatar");
    assert_eq!(content[0].left(), area.left() + column);
    assert_eq!(content[1].left(), content[0].left(), "lined up");
    assert_eq!(
        content[2].right(),
        area.right() - column,
        "mine on the right"
    );
}
