//! Phase timings use the real loader with one timestamp per phase boundary.

use std::{
    hint::black_box,
    time::{Duration, Instant},
};

use egui_component::ecml::{Builder, Source};

use crate::{ROUNDS, hello_world, report};

#[allow(dead_code)]
#[path = "../../examples/ecml_todo_app/main.rs"]
mod todo_example;

const PHASES: [&str; 5] = [
    "source",
    "parse and imports",
    "registry",
    "compile",
    "mount and cleanup",
];
const LOADS_PER_SAMPLE: u32 = 200;

pub fn run() {
    println!("\nECML Load Phases");
    measure("Hello World", hello_world::builder, || {
        Source::inline("counter.ecml", hello_world::TEMPLATE)
    });
    measure(
        "Todo app (root and 3 imports)",
        todo_example::builder,
        || {
            Source::inline(
                "todos.ecml",
                include_str!("../../examples/ecml_todo_app/todos.ecml"),
            )
            .with_import(
                "panel.ecml",
                include_str!("../../examples/ecml_todo_app/panel.ecml"),
            )
            .with_import(
                "todo_row.ecml",
                include_str!("../../examples/ecml_todo_app/todo_row.ecml"),
            )
            .with_import(
                "empty_state.ecml",
                include_str!("../../examples/ecml_todo_app/empty_state.ecml"),
            )
        },
    );
}

fn measure<S: 'static>(label: &str, builder: impl Fn() -> Builder<S>, source: impl Fn() -> Source) {
    println!("  {label}");
    let mut samples = [[0.0; ROUNDS]; PHASES.len()];
    let mut totals = [0.0; ROUNDS];
    for (round, total) in totals.iter_mut().enumerate() {
        let mut elapsed = [Duration::ZERO; PHASES.len()];
        for _ in 0..LOADS_PER_SAMPLE {
            let builder = builder();
            let source = source();
            let mut index = 0;
            let mut previous = Instant::now();
            let view = builder
                .load_with_stage_observer(source, |phase| {
                    let now = Instant::now();
                    assert_eq!(PHASES[index], phase);
                    elapsed[index] += now - previous;
                    previous = now;
                    index += 1;
                })
                .unwrap();
            assert_eq!(index, PHASES.len());
            drop(black_box(view));
        }
        for (sample, phase) in samples.iter_mut().zip(elapsed) {
            sample[round] = phase.as_secs_f64() * 1e6 / f64::from(LOADS_PER_SAMPLE);
        }
        *total = samples.iter().map(|sample| sample[round]).sum();
    }
    for (phase, sample) in PHASES.into_iter().zip(&mut samples) {
        report(phase, sample, "us/load");
    }
    report("total", &mut totals, "us/load");
}
