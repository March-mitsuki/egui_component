use std::time::Duration;

use egui::{Align, CentralPanel, Context, FullOutput, InnerResponse, Layout, Ui, vec2};
use egui_component::{
    components::{button, card, separator, switch, text, text_edit},
    ecml::{Source, View},
    font::weight::FontWeight,
    theme::{Theme, UiTheme},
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
            context: Context::default(),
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

    fn frame(&mut self, themes: &UiTheme) -> (Duration, FullOutput) {
        crate::frame(&self.context, vec2(480.0, 460.0), Vec::new(), |ui| {
            let (theme, mut visuals) = if self.state.dark {
                (&themes.dark, egui::Visuals::dark())
            } else {
                (&themes.light, egui::Visuals::light())
            };
            visuals.panel_fill = theme.colors.bg.base;
            ui.ctx().set_visuals(visuals);
            CentralPanel::default().show(ui, |ui| {
                let top_space = ((ui.available_height() - self.card_height) / 2.0
                    - ui.spacing().item_spacing.y)
                    .max(0.0);
                if self.state.top_space != top_space {
                    self.state.top_space = top_space;
                    ui.ctx().request_discard("center the counter card");
                }

                self.card_height = if let Some(view) = &mut self.view {
                    view.show(ui, theme, &mut self.state);
                    view.response("page").unwrap().rect.height()
                } else {
                    draw_rust(ui, theme, &mut self.state)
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

fn draw_rust(ui: &mut Ui, theme: &Theme, state: &mut State) -> f32 {
    ui.with_layout(Layout::top_down(Align::Center), |ui| {
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.set_height(state.top_space)
        });
        ui.allocate_ui_with_layout(
            vec2(400.0_f32.min(ui.available_width()), ui.available_height()),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_max_width(400.0);
                card::render(
                    ui,
                    |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.vertical(|ui| draw_contents(ui, theme, state));
                    },
                    card::Style::new_lg(theme),
                );
            },
        )
        .response
        .rect
        .height()
    })
    .inner
}

fn draw_contents(ui: &mut Ui, theme: &Theme, state: &mut State) {
    ui.spacing_mut().item_spacing.y = 12.0;
    let options = text::Options::default;
    let normal = || text::Style::new(theme);
    let small = || normal().size(theme.text_size.sm);
    let mut toggle_theme = false;
    let mut increment = false;
    let mut reset = false;

    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        row(ui, Layout::left_to_right(Align::Center), |ui| {
            text::render(
                ui,
                "ECML live preview",
                text::Style::new_heading(theme),
                options(),
            );
            row(ui, Layout::right_to_left(Align::Center), |ui| {
                toggle_theme = button::render(
                    ui,
                    state.theme_label(),
                    button::Style::new_ghost_sm(theme),
                    Default::default(),
                )
                .clicked();
            });
        });
    });
    text::render(
        ui,
        "Edit and save counter.ecml while the app runs.",
        small().color(theme.colors.fg.subtle),
        options(),
    );
    text_edit::render(
        ui,
        &mut state.name,
        text_edit::Style::new_outline_md(theme),
        text_edit::Options::default().placeholder("Your name"),
    );
    text::render(ui, &format!("Hello, {}", state.name), normal(), options());
    separator::render(ui, 1.0);
    text::render(
        ui,
        "Count",
        small().color(theme.colors.fg.subtle),
        options(),
    );
    text::render(
        ui,
        &state.count.to_string(),
        normal()
            .size(theme.text_size.xl)
            .font_weight(FontWeight::Bold),
        options(),
    );
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        row(ui, Layout::left_to_right(Align::Center), |ui| {
            switch::render(
                ui,
                &mut state.enabled,
                switch::Style::new_sm(theme),
                switch::Options::default().aria_label("Enable increment"),
            );
            text::render(ui, "Enable increment", small(), options());
            row(ui, Layout::right_to_left(Align::Center), |ui| {
                let options = if state.can_increment() {
                    button::Options::default()
                } else {
                    button::Options::default().state(button::ButtonState::Disable)
                };
                increment =
                    button::render(ui, "Increment", button::Style::new_solid_md(theme), options)
                        .clicked();
                reset = button::render(
                    ui,
                    "Reset",
                    button::Style::new_outline_md(theme),
                    Default::default(),
                )
                .clicked();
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

pub fn run(themes: &UiTheme) {
    println!("\nECML Hello World");
    let mut rust = Counter::new(None);
    let mut ecml = Counter::new(Some(view()));
    for _ in 0..3 {
        let (_, rust_output) = rust.frame(themes);
        let (_, ecml_output) = ecml.frame(themes);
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
            let (time, output) = rust.frame(themes);
            output.drop_without_applying_deltas();
            time
        },
        || {
            let (time, output) = ecml.frame(themes);
            output.drop_without_applying_deltas();
            time
        },
    );
}
