use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use egui_component::{
    components::text,
    ecml::{self, Source, View},
    theme::Theme,
};

use crate::{ROUNDS, report};
const FRAMES_PER_SAMPLE: u32 = 600;
const LOADS_PER_SAMPLE: u32 = 1_000;

#[derive(Clone, Copy, Debug)]
enum Scenario {
    StaticText,
    BoundText,
    List,
}

struct State {
    count: i32,
    rows: Vec<i32>,
}

impl Scenario {
    fn label_count(self) -> usize {
        match self {
            Self::StaticText | Self::BoundText => 20,
            Self::List => 100,
        }
    }

    fn template(self) -> String {
        let body = match self {
            Self::StaticText => "<text>Item</text>".repeat(self.label_count()),
            Self::BoundText => "<text>Item {{ count }}</text>".repeat(self.label_count()),
            Self::List => r#"<text e-for="row in rows">Item {{ row.value }}</text>"#.into(),
        };
        format!("<template>{body}</template>")
    }

    fn builder(self) -> ecml::Builder<State> {
        match self {
            Self::StaticText => View::builder(),
            Self::BoundText => View::builder().bind("count", |state: &State| state.count),
            Self::List => View::builder().list(
                "rows",
                |state: &State| Box::new(state.rows.iter()),
                |state, key| state.rows.iter_mut().find(|row| *row == key),
                |row| *row,
                |row| row.bind("value", |_, value| *value),
            ),
        }
    }

    fn draw_rust(self, ui: &mut egui::Ui, theme: &Theme, state: &State, scoped: bool) {
        let mut label = |key: usize, content: &str| {
            let draw = |ui: &mut egui::Ui| {
                text::render(
                    ui,
                    content,
                    text::Style::new(theme),
                    text::Options::default(),
                );
            };
            if scoped {
                ui.scope_builder(egui::UiBuilder::new().scope_id(egui::Id::unique(key)), draw);
            } else {
                draw(ui);
            }
        };

        match self {
            Self::StaticText => {
                for index in 0..self.label_count() {
                    label(index, "Item");
                }
            }
            Self::BoundText => {
                for index in 0..self.label_count() {
                    label(index, &format!("Item {}", state.count));
                }
            }
            Self::List => {
                for &row in &state.rows {
                    label(row as usize, &format!("Item {row}"));
                }
            }
        }
    }
}

struct Run {
    context: egui::Context,
    state: State,
    scoped: bool,
    view: Option<View<State>>,
}

impl Run {
    fn new(scoped: bool, view: Option<View<State>>) -> Self {
        Self {
            context: egui::Context::default(),
            state: State {
                count: 0,
                rows: (0..100).collect(),
            },
            scoped,
            view,
        }
    }

    fn sample(&mut self, scenario: Scenario, theme: &Theme, frames: u32) -> f64 {
        let mut elapsed = Duration::ZERO;
        for frame in 0..frames {
            self.state.count = (self.state.count + 1) % 100;
            let (draw_time, output) =
                crate::frame(&self.context, egui::vec2(800.0, 3000.0), Vec::new(), |ui| {
                    if let Some(view) = &mut self.view {
                        view.show(ui, theme, &mut self.state);
                    } else {
                        scenario.draw_rust(ui, theme, &self.state, self.scoped);
                    }
                });
            elapsed += draw_time;
            if frame == 0 {
                let labels = output
                    .shapes
                    .iter()
                    .filter(|shape| matches!(&shape.shape, egui::Shape::Text(_)))
                    .count();
                assert_eq!(
                    labels,
                    scenario.label_count(),
                    "visible labels in {scenario:?}"
                );
            }
            black_box(output).drop_without_applying_deltas();
        }
        elapsed.as_secs_f64() * 1e6 / f64::from(frames)
    }
}

fn sample_load(scenario: Scenario, template: &str) -> f64 {
    let mut elapsed = Duration::ZERO;
    for _ in 0..LOADS_PER_SAMPLE {
        let builder = scenario.builder();
        let source = Source::inline("bench.ecml", template);
        let start = Instant::now();
        let view = black_box(builder.load(source).unwrap());
        elapsed += start.elapsed();
        drop(view);
    }
    elapsed.as_secs_f64() * 1e6 / f64::from(LOADS_PER_SAMPLE)
}

pub fn run(theme: &Theme) {
    println!("\nECML Base");
    for scenario in [Scenario::StaticText, Scenario::BoundText, Scenario::List] {
        let template = scenario.template();
        let view = scenario
            .builder()
            .load(Source::inline("bench.ecml", &template))
            .unwrap();
        let mut runs = [
            Run::new(false, None),
            Run::new(true, None),
            Run::new(false, Some(view)),
        ];
        for run in &mut runs {
            run.sample(scenario, theme, 200);
        }

        let mut draw_samples = [[0.0; ROUNDS]; 3];
        let mut load_samples = [0.0; ROUNDS];
        for (round, load_sample) in load_samples.iter_mut().enumerate() {
            *load_sample = sample_load(scenario, &template);
            // Rotate execution order so one mode does not always run first.
            for offset in 0..runs.len() {
                let index = (round + offset) % runs.len();
                draw_samples[index][round] = runs[index].sample(scenario, theme, FRAMES_PER_SAMPLE);
            }
        }

        println!("{scenario:?} ({} labels)", scenario.label_count());
        report("ECML load", &mut load_samples, "us/load");
        for (label, samples) in ["Rust", "Rust + scope", "ECML"]
            .into_iter()
            .zip(&mut draw_samples)
        {
            report(label, samples, "us/frame");
        }
    }
}
