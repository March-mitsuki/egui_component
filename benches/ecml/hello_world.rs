use egui_component::font::Font;
use std::time::Duration;

use egui::{Align, CentralPanel, Context, FullOutput, InnerResponse, Layout, Ui, vec2};
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        card::{Card, CardStyle},
        separator::Separator,
        switch::{Switch, SwitchStyle},
        text::{Text, TextStyle, TextVariant},
        text_edit::TextEdit,
    },
    ecml::{Source, View},
    font::FontWeight,
    theme::{ButtonSize, ButtonVariant, CardSize, SwitchSize},
};

pub(super) const TEMPLATE: &str = include_str!("../../examples/ecml_hello_world/counter.ecml");

pub(super) struct State {
    name: String,
    count: i32,
    enabled: bool,
    dark: bool,
    top_space: f32,
}

impl State {
    fn can_increment(&self) -> bool {
        self.enabled && self.count < 10
    }

    fn theme_label(&self) -> &'static str {
        if self.dark { "Light mode" } else { "Dark mode" }
    }
}

pub(super) fn builder() -> egui_component::ecml::Builder<State> {
    View::<State>::builder()
        .model("name", |s| s.name.clone(), |s, value| s.name = value)
        .model("enabled", |s| s.enabled, |s, value| s.enabled = value)
        .bind("count", |s| s.count)
        .bind("top_space", |s| s.top_space)
        .bind("can_increment", State::can_increment)
        .bind("theme_label", |s| s.theme_label().to_owned())
        .on("increment", |s| s.count += 1)
        .on("reset", |s| s.count = 0)
        .on("toggle_theme", |s| s.dark = !s.dark)
}

fn view() -> View<State> {
    builder()
        .load(Source::inline("counter.ecml", TEMPLATE))
        .unwrap()
}

struct Counter {
    context: Context,
    state: State,
    card_height: f32,
    view: Option<View<State>>,
}

impl Counter {
    fn new(view: Option<View<State>>) -> Self {
        Self {
            context: crate::context(),
            state: State {
                name: "Ada".into(),
                count: 4,
                enabled: true,
                dark: true,
                top_space: 0.0,
            },
            card_height: 0.0,
            view,
        }
    }

    fn frame(&mut self) -> (Duration, FullOutput) {
        crate::frame(&self.context, vec2(480.0, 460.0), Vec::new(), |ui| {
            // As the example's host: egui's mode follows `dark`, and the components
            // draw the theme's half for it.
            if ui.visuals().dark_mode != self.state.dark {
                ui.ctx().set_theme(if self.state.dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                });
                ui.ctx().request_discard("switch between light and dark");
            }
            let page = egui_component::theme::current(ui).colors.bg.base;
            let panel = egui::Frame::central_panel(ui.style()).fill(page);
            CentralPanel::default().frame(panel).show(ui, |ui| {
                let top_space = ((ui.available_height() - self.card_height) / 2.0
                    - ui.spacing().item_spacing.y)
                    .max(0.0);
                if self.state.top_space != top_space {
                    self.state.top_space = top_space;
                    ui.ctx().request_discard("center the counter card");
                }

                self.card_height = if let Some(view) = &mut self.view {
                    view.show(ui, &mut self.state);
                    view.response("page").unwrap().rect.height()
                } else {
                    draw_rust(ui, &mut self.state)
                };
            });
        })
    }
}

fn row<R>(ui: &mut Ui, layout: Layout, draw: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), ui.spacing().interact_size.y),
        layout,
        draw,
    )
}

fn draw_rust(ui: &mut Ui, state: &mut State) -> f32 {
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.set_height(state.top_space)
        });
        ui.allocate_ui_with_layout(
            vec2(400.0_f32.min(ui.available_width()), ui.available_height()),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_max_width(400.0);
                let style = CardStyle::builder().size(CardSize::Lg).build(ui);
                Card::new().style(style).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.vertical(|ui| draw_contents(ui, state));
                });
            },
        )
        .response
        .rect
        .height()
    })
    .inner
}

fn draw_contents(ui: &mut Ui, state: &mut State) {
    ui.spacing_mut().item_spacing.y = 12.0;
    let theme = egui_component::theme::current(ui);
    let normal = TextStyle::builder().build(ui);
    let small = TextStyle {
        font: Font::new(theme.text_size.sm, FontWeight::Regular),
        ..normal.clone()
    };
    let subtle = TextStyle {
        color: theme.colors.fg.subtle,
        ..small.clone()
    };
    let mut toggle_theme = false;
    let mut increment = false;
    let mut reset = false;

    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        row(ui, Layout::left_to_right(Align::Center), |ui| {
            let heading = TextStyle::builder().variant(TextVariant::Heading).build(ui);
            ui.add(Text::new("ECML live preview").style(heading));
            row(ui, Layout::right_to_left(Align::Center), |ui| {
                let ghost = ButtonStyle::builder()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .build(ui);
                toggle_theme = ui
                    .add(Button::new(state.theme_label()).style(ghost))
                    .clicked();
            });
        });
    });
    ui.add(Text::new("Edit and save counter.ecml while the app runs.").style(subtle.clone()));
    ui.add(TextEdit::singleline(&mut state.name).hint_text("Your name"));
    ui.add(Text::new(format!("Hello, {}", state.name)).style(normal.clone()));
    ui.add(Separator::new());
    ui.add(Text::new("Count").style(subtle));
    let count = TextStyle {
        font: Font::new(theme.text_size.xl, FontWeight::Bold),
        ..normal
    };
    ui.add(Text::new(state.count.to_string()).style(count));
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        row(ui, Layout::left_to_right(Align::Center), |ui| {
            let switch = SwitchStyle::builder().size(SwitchSize::Sm).build(ui);
            ui.add(
                Switch::new(&mut state.enabled)
                    .style(switch)
                    .aria_label("Enable increment"),
            );
            ui.add(Text::new("Enable increment").style(small));
            row(ui, Layout::right_to_left(Align::Center), |ui| {
                increment = ui
                    .add_enabled(state.can_increment(), Button::new("Increment"))
                    .clicked();
                let outline = ButtonStyle::builder()
                    .variant(ButtonVariant::Outline)
                    .build(ui);
                reset = ui.add(Button::new("Reset").style(outline)).clicked();
            });
        });
    });
    if toggle_theme {
        state.dark = !state.dark;
    }
    if increment {
        state.count += 1;
    }
    if reset {
        state.count = 0;
    }
}

pub fn run() {
    println!("\nECML Hello World");
    let mut rust = Counter::new(None);
    let mut ecml = Counter::new(Some(view()));
    for _ in 0..3 {
        let (_, rust_output) = rust.frame();
        let (_, ecml_output) = ecml.frame();
        assert_eq!(
            crate::painted_text(&rust_output),
            crate::painted_text(&ecml_output)
        );
        rust_output.drop_without_applying_deltas();
        ecml_output.drop_without_applying_deltas();
    }
    crate::compare(
        "Counter, idle",
        400,
        || {
            let (time, output) = rust.frame();
            output.drop_without_applying_deltas();
            time
        },
        || {
            let (time, output) = ecml.frame();
            output.drop_without_applying_deltas();
            time
        },
    );
}
