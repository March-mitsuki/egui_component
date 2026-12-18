use std::time::Duration;

use egui::{Align, Context, Event, Layout, PointerButton, Pos2, Response, Ui, vec2};
use egui_component::{
    components::{button::Button, switch::Switch, text_edit::TextEdit},
    ecml::{Source, View},
};

const TEMPLATE: &str = r#"
<layout>
    <text_edit id="draft" e-model="draft" placeholder="Your name" />
    <switch id="enabled" e-model="enabled" aria_label="Enabled" />
    <button id="submit" @click="submit">Submit</button>
</layout>
"#;

#[derive(Default)]
struct State {
    draft: String,
    enabled: bool,
    submitted: String,
}

impl State {
    fn submit(&mut self) {
        self.submitted = std::mem::take(&mut self.draft);
    }
}

fn view() -> View<State> {
    View::<State>::builder()
        .model(
            "draft",
            |state| state.draft.clone(),
            |state, value| state.draft = value,
        )
        .model(
            "enabled",
            |state| state.enabled,
            |state, value| state.enabled = value,
        )
        .on("submit", State::submit)
        .load(Source::inline("interaction.ecml", TEMPLATE))
        .unwrap()
}

struct Targets {
    draft: Response,
    enabled: Pos2,
    submit: Pos2,
}

fn draw_rust(ui: &mut Ui, state: &mut State) -> Targets {
    ui.with_layout(Layout::top_down(Align::Min), |ui| {
        let draft = ui.add(TextEdit::singleline(&mut state.draft).placeholder("Your name"));
        let enabled = ui.add(Switch::new(&mut state.enabled).aria_label("Enabled"));
        let submit = ui.add(Button::new("Submit"));
        if submit.clicked() {
            state.submit();
        }
        Targets {
            draft,
            enabled: enabled.rect.center(),
            submit: submit.rect.center(),
        }
    })
    .inner
}

struct Form {
    context: Context,
    state: State,
    view: Option<View<State>>,
}

impl Form {
    fn new(view: Option<View<State>>) -> Self {
        Self {
            context: crate::context(),
            state: State::default(),
            view,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> (Duration, Targets) {
        let mut targets = None;
        let (time, output) = crate::frame(&self.context, vec2(480.0, 460.0), events, |ui| {
            if let Some(view) = &mut self.view {
                view.show(ui, &mut self.state);
            } else {
                targets = Some(draw_rust(ui, &mut self.state));
            }
        });
        output.drop_without_applying_deltas();
        let targets = if let Some(view) = &self.view {
            Targets {
                draft: view.response("draft").unwrap().clone(),
                enabled: view.response("enabled").unwrap().rect.center(),
                submit: view.response("submit").unwrap().rect.center(),
            }
        } else {
            targets.unwrap()
        };
        (time, targets)
    }

    fn type_character(&mut self) -> Duration {
        self.state.draft.clear();
        let (_, targets) = self.frame(Vec::new());
        targets.draft.request_focus();
        let (time, _) = self.frame(vec![Event::Text("x".into())]);
        assert_eq!(self.state.draft, "x");
        time
    }

    fn click(&mut self, pos: Pos2) -> Duration {
        let pointer_button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        self.frame(vec![Event::PointerMoved(pos), pointer_button(true)]);
        self.frame(vec![pointer_button(false)]).0
    }

    fn toggle(&mut self) -> Duration {
        let previous = self.state.enabled;
        let (_, targets) = self.frame(Vec::new());
        let time = self.click(targets.enabled);
        assert_eq!(self.state.enabled, !previous);
        time
    }

    fn submit(&mut self) -> Duration {
        self.state.draft.clear();
        self.state.draft.push_str("Ada");
        self.state.submitted.clear();
        let (_, targets) = self.frame(Vec::new());
        let time = self.click(targets.submit);
        assert_eq!(self.state.submitted, "Ada");
        assert!(self.state.draft.is_empty());
        time
    }
}

pub fn run() {
    println!("\nECML Interaction");
    for (label, action) in [
        (
            "Type one character",
            Form::type_character as fn(&mut Form) -> Duration,
        ),
        ("Toggle switch, pointer release", Form::toggle),
        ("Click Submit, pointer release", Form::submit),
    ] {
        let mut rust = Form::new(None);
        let mut ecml = Form::new(Some(view()));
        crate::compare(label, 200, || action(&mut rust), || action(&mut ecml));
    }
}
