//! Run with `cargo bench --features ecml --bench ecml`.
//!
//! To collect stack samples, run the optimized benchmark with
//! `-- --profile-todo <rust|scoped|ecml> <rows> <seconds>` and attach a sampler
//! to the printed PID.
//!
//! Pass `-- --scrolled` to run only the long lists in a scroll area.
//!
//! Use `--features ecml-bench` and pass `-- --alloc-todo` or `-- --load-stages`
//! for the instrumented measurements. Use the plain `ecml` feature for CPU
//! timing and sampling so the counting allocator is absent.
//!
//! Frame timings sum the time inside egui's UI callback across all passes of
//! one frame. Setup, input delivery by the host, tessellation, and GPU work
//! are outside the timed region. Loading is reported separately by the base.
#[cfg(feature = "ecml-bench")]
mod allocation;
mod base;
mod hello_world;
mod interaction;
#[cfg(feature = "ecml-bench")]
mod load;
mod todo;

use std::time::{Duration, Instant};

use egui::{Context, Event, FullOutput, Pos2, RawInput, Rect, Shape, Ui, Vec2};
use egui_component::theme::UiTheme;

const ROUNDS: usize = 12;

fn main() {
    let args: Vec<_> = std::env::args()
        .skip(1)
        .filter(|arg| arg != "--bench")
        .collect();
    match args.first().map(String::as_str) {
        Some("--scrolled") => {
            todo::run_scrolled();
            return;
        }
        Some("--profile-todo") => {
            todo::profile(&args[1..]);
            return;
        }
        #[cfg(feature = "ecml-bench")]
        Some("--alloc-todo") => {
            todo::allocations();
            return;
        }
        #[cfg(feature = "ecml-bench")]
        Some("--load-stages") => {
            load::run();
            return;
        }
        Some(arg) => panic!("unknown benchmark option: {arg}"),
        None => {}
    }
    base::run();
    hello_world::run();
    todo::run();
    todo::run_scrolled();
    interaction::run();
}

/// A context drawing the examples' theme in light mode.
fn context() -> Context {
    let context = Context::default();
    let theme = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json")).unwrap();
    egui_component::set_theme(&context, theme);
    context.set_theme(egui::Theme::Light);
    context
}

fn frame(
    context: &Context,
    size: Vec2,
    events: Vec<Event>,
    mut draw: impl FnMut(&mut Ui),
) -> (Duration, FullOutput) {
    let mut elapsed = Duration::ZERO;
    let output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            events,
            ..Default::default()
        },
        |ui| {
            let start = Instant::now();
            draw(ui);
            elapsed += start.elapsed();
        },
    );
    (elapsed, output)
}

fn compare(
    label: &str,
    frames_per_sample: u32,
    mut rust: impl FnMut() -> Duration,
    mut ecml: impl FnMut() -> Duration,
) {
    let [rust, ecml] = compare_modes(
        label,
        frames_per_sample,
        ["Rust", "ECML"],
        [&mut rust, &mut ecml],
    );
    println!(
        "    ECML - Rust  {:+.2} us/frame ({:+.1}%)",
        ecml - rust,
        100.0 * (ecml / rust - 1.0)
    );
}

fn compare_modes<const N: usize>(
    label: &str,
    frames_per_sample: u32,
    labels: [&str; N],
    mut draw: [&mut dyn FnMut() -> Duration; N],
) -> [f64; N] {
    println!("  {label}");
    let mut samples: [Vec<f64>; N] = std::array::from_fn(|_| Vec::with_capacity(ROUNDS));
    for draw in &mut draw {
        for _ in 0..frames_per_sample.min(100) {
            draw();
        }
    }
    for round in 0..ROUNDS {
        // Rotate order to limit bias from clock or workload drift.
        for offset in 0..N {
            let index = (round + offset) % N;
            let elapsed: Duration = (0..frames_per_sample).map(|_| draw[index]()).sum();
            samples[index].push(elapsed.as_secs_f64() * 1e6 / f64::from(frames_per_sample));
        }
    }
    std::array::from_fn(|index| report(labels[index], &mut samples[index], "us/frame"))
}

fn report(label: &str, samples: &mut [f64], unit: &str) -> f64 {
    samples.sort_by(f64::total_cmp);
    let median = (samples[(samples.len() - 1) / 2] + samples[samples.len() / 2]) / 2.0;
    let lower = samples[samples.len() / 4];
    let upper = samples[samples.len() * 3 / 4];
    println!("    {label:<12} {median:>7.2} {unit}   (middle 50%: {lower:.2}–{upper:.2})");
    median
}

fn painted_text(output: &FullOutput) -> Vec<&str> {
    fn append<'a>(shape: &'a Shape, text: &mut Vec<&'a str>) {
        match shape {
            Shape::Text(shape) => text.push(shape.galley.text()),
            Shape::Vec(shapes) => {
                for shape in shapes {
                    append(shape, text);
                }
            }
            _ => {}
        }
    }

    let mut text = Vec::new();
    for shape in &output.shapes {
        append(&shape.shape, &mut text);
    }
    text
}
