//! Shows where each frame's time goes, in a window and on the console. Only with the
//! `profiling` feature.
//!
//! [`collect`] times the scopes that egui, its backend and `egui_component` mark,
//! [`report`] adds them up, and [`window`] draws the report that the console prints.
mod collect;
mod report;
mod window;

use std::collections::VecDeque;

use eframe::egui::{self, Context, FullOutput};

use report::{Counts, Frame, Frames, Report, Surroundings};

pub use collect::layer;

/// The log target of the console's report.
pub const LOG_TARGET: &str = "performance";
/// Seconds of frames in a report, and between two on the console.
const SPAN: f64 = 5.0;
/// Seconds between two updates of the window's numbers.
const REFRESH: f64 = 0.25;
/// Seconds a recording takes.
const RECORDING: f64 = 10.0;
/// A longer time between two frames is a hidden browser tab or a suspended computer.
const PAUSE: f64 = 1.0;
/// Frames in the window's graph.
const GRAPH: usize = 240;

/// Times the scopes on the Web, where nothing else listens to `tracing`.
#[cfg(target_arch = "wasm32")]
pub fn init() {
    use tracing_subscriber::layer::SubscriberExt as _;
    let subscriber = tracing_subscriber::registry().with(layer());
    tracing::subscriber::set_global_default(subscriber).ok();
}

fn print(text: &str) {
    #[cfg(target_arch = "wasm32")]
    log::info!(target: LOG_TARGET, "{text}");
    #[cfg(not(target_arch = "wasm32"))]
    tracing::info!(target: LOG_TARGET, "{text}");
}

/// Counts what egui hands to its backend.
#[derive(Default)]
struct Output {
    counts: Counts,
    /// Whether the last frame asked for the next one at once.
    continues: bool,
}

impl egui::Plugin for Output {
    fn debug_name(&self) -> &'static str {
        "performance"
    }

    fn on_end_pass(&mut self, _ui: &mut egui::Ui) {
        self.counts.passes += 1;
    }

    fn output_hook(&mut self, _ctx: &Context, output: &mut FullOutput) {
        self.counts.shapes += output.shapes.len();
        for deltas in output.textures_delta.set.values() {
            for delta in deltas {
                let image = &delta.image;
                self.counts.uploads += 1;
                self.counts.uploaded_bytes +=
                    image.width() * image.height() * image.bytes_per_pixel();
            }
        }
        self.continues = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .is_some_and(|viewport| viewport.repaint_delay.is_zero());
    }
}

struct Recording {
    start: f64,
    frames: Frames,
}

pub struct Performance {
    pub open: bool,
    /// The frame being drawn: when it started, its number, what asked for it, when its UI
    /// was begun, and seconds in the UI and in the window so far.
    start: f64,
    number: Option<u64>,
    causes: Vec<String>,
    begun: f64,
    ui: f64,
    window: f64,
    /// The last [`SPAN`], in parts of [`REFRESH`] that start at the time given.
    parts: VecDeque<(f64, Frames)>,
    /// The interval and the CPU time of the last frames.
    graph: VecDeque<(Option<f64>, f64)>,
    around: Surroundings,
    report: Report,
    budget: f64,
    refreshed: f64,
    /// When the console last got a report, and the frames since.
    printed: f64,
    unprinted: u32,
    stalled: f64,
    recording: Option<Recording>,
    recorded: Option<Report>,
    view: window::View,
}

impl Performance {
    pub fn new() -> Self {
        Self {
            open: true,
            start: 0.0,
            number: None,
            causes: vec![],
            begun: 0.0,
            ui: 0.0,
            window: 0.0,
            parts: VecDeque::new(),
            graph: VecDeque::new(),
            around: Surroundings {
                cost_of_timing: collect::cost_of_timing(),
                ..Default::default()
            },
            report: Report::default(),
            budget: 1.0 / 60.0,
            refreshed: 0.0,
            printed: 0.0,
            unprinted: 0,
            stalled: f64::NEG_INFINITY,
            recording: None,
            recorded: None,
            view: window::View::Live,
        }
    }

    /// Call it before the app draws its UI. `cpu_usage` is eframe's for the frame before.
    pub fn begin(&mut self, ctx: &Context, cpu_usage: Option<f32>) {
        let number = ctx.cumulative_frame_nr();
        // A frame can have more than one pass.
        if self.number != Some(number) {
            let now = collect::now();
            self.finish(ctx, now, cpu_usage);
            self.start = now;
            self.number = Some(number);
        }
        self.begun = collect::now();
    }

    /// Call it after the app drew its UI, to draw the window over it.
    pub fn end(&mut self, ctx: &Context) {
        let drawn = collect::now();
        self.ui += drawn - self.begun;
        self.show(ctx);
        self.window += collect::now() - drawn;
    }

    /// Adds the frame before, now that it was painted too.
    fn finish(&mut self, ctx: &Context, now: f64, cpu_usage: Option<f32>) {
        let output = ctx.plugin_or_default::<Output>();
        let (counts, continues) = {
            let mut output = output.lock();
            (std::mem::take(&mut output.counts), output.continues)
        };
        let collected = collect::take();
        // Why this frame is drawn, without the window's own updates.
        let causes: Vec<_> = ctx
            .repaint_causes()
            .iter()
            .filter(|cause| cause.file != file!())
            .map(|cause| format!("{}:{}", short_path(cause.file), cause.line))
            .collect();
        // Something else may be waiting for a later time, such as a toast for its end. That
        // is a cause too, but this frame is then only the window's own update.
        let own_update = !continues
            && ctx
                .repaint_causes()
                .iter()
                .any(|cause| cause.file == file!());
        let asked_for =
            (!causes.is_empty() && !own_update) || ctx.input(|i| !i.raw.events.is_empty());
        let causes = std::mem::replace(&mut self.causes, causes);
        let (ui, window) = (
            std::mem::take(&mut self.ui),
            std::mem::take(&mut self.window),
        );
        if self.number.is_some() {
            let interval = now - self.start;
            let mut frame = Frame {
                interval: (continues && interval < PAUSE).then_some(interval),
                cpu: cpu_usage.map_or(ui + window, f64::from),
                stages: [0.0; report::STAGES.len()],
                collected,
                counts,
                causes,
            };
            frame.stages[report::UI] = ui;
            frame.stages[report::THIS_WINDOW] = window;
            frame.stages_from_scopes();
            self.add(&frame, now);
        }
        if asked_for {
            // The numbers settle once the app rests. An update that only this asked for does
            // not ask for another, so the app can rest.
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(REFRESH));
        }
        // egui wakes a little early, and nothing wakes an app at rest again.
        if !asked_for || now - self.refreshed >= REFRESH {
            self.refreshed = now;
            self.refresh(ctx, now, !asked_for);
        }
    }

    fn add(&mut self, frame: &Frame, now: f64) {
        match self.parts.back_mut() {
            Some((start, part)) if now - *start < REFRESH => part.add(frame),
            _ => {
                let mut part = Frames::default();
                part.add(frame);
                self.parts.push_back((now, part));
            }
        }
        if let Some(recording) = &mut self.recording {
            recording.frames.add(frame);
        }
        self.graph.push_back((frame.interval, frame.cpu));
        if self.graph.len() > GRAPH {
            self.graph.pop_front();
        }
        if self.unprinted == 0 {
            self.printed = now;
        }
        self.unprinted += 1;
        if now - self.stalled > 1.0
            && let Some(stall) = report::stall(frame)
        {
            self.stalled = now;
            print(&format!("Stall: {stall}"));
            self.around.stall = Some(stall);
        }
    }

    /// Makes the report anew and prints it when it is time to, or when the app comes to
    /// `rest`.
    fn refresh(&mut self, ctx: &Context, now: f64, rest: bool) {
        self.parts.retain(|(start, _)| now - start < SPAN);
        (self.around.textures, self.around.texture_bytes) = {
            let textures = ctx.tex_manager();
            let textures = textures.read();
            let bytes = textures.allocated().map(|(_, meta)| meta.bytes_used());
            (textures.num_allocated(), bytes.sum())
        };
        let mut frames = Frames::default();
        for (_, part) in &self.parts {
            frames.merge(part);
        }
        self.budget = frames.budget();
        if frames.count() > 0 {
            self.report = Report::new(&frames, &self.around);
        }
        // A few frames, such as for a pointer that moved, are not worth a report.
        if now - self.printed >= SPAN || (rest && self.unprinted >= 30) {
            if self.unprinted >= 30 {
                print(&self.report.to_string());
            }
            self.unprinted = 0;
        }
        if self
            .recording
            .as_ref()
            .is_some_and(|recording| now - recording.start >= RECORDING)
            && let Some(recording) = self.recording.take()
        {
            let report = Report::new(&recording.frames, &self.around);
            print(&format!("Recorded {RECORDING} s. {report}"));
            self.recorded = Some(report);
            self.view = window::View::Recorded;
        }
    }

    fn record(&mut self) {
        self.recording = Some(Recording {
            start: collect::now(),
            frames: Frames::default(),
        });
    }

    fn show(&mut self, ctx: &Context) {
        window::show(self, ctx);
        if let Some(recording) = &self.recording {
            // It ends on time in an app at rest too.
            let left = (recording.start + RECORDING - collect::now()).clamp(0.05, 1.0);
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
        }
    }
}

/// A source file without the folders before its crate's.
fn short_path(file: &str) -> String {
    let file = file.replace('\\', "/");
    let parts: Vec<_> = file.split('/').collect();
    let source = parts.iter().rposition(|part| *part == "src").unwrap_or(0);
    parts[source.saturating_sub(1)..].join("/")
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_component::theme::UiTheme;

    #[test]
    fn a_path_starts_at_its_crate() {
        let registry = r"C:\Users\me\.cargo\registry\src\index-1\egui-0.38.1\src\context.rs";
        assert_eq!(short_path(registry), "egui-0.38.1/src/context.rs");
        assert_eq!(
            short_path("src/animation/clock.rs"),
            "src/animation/clock.rs"
        );
        assert_eq!(short_path("main.rs"), "main.rs");
    }

    #[test]
    fn the_window_lets_an_app_rest_that_waits_for_later() {
        let ctx = Context::default();
        let mut performance = Performance::new();
        performance.open = false;
        let later = std::time::Duration::from_secs(60);
        // Called like this it is not this file that asks, which would be taken for the window.
        let ask: fn(&Context, std::time::Duration) = Context::request_repaint_after;
        let mut run = || {
            let mut output = ctx.run_ui(Default::default(), |ui| {
                performance.begin(ui.ctx(), None);
                ask(ui.ctx(), later);
                performance.end(ui.ctx());
            });
            output.textures_delta.clear();
            output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
        };
        for _ in 0..4 {
            run();
        }
        // One update may still be due, but it does not ask for another.
        assert!(run() == later || run() == later);
    }

    /// Draws frames at 60 Hz, each asking for the next if `busy`; returns whether the last
    /// one asked for another.
    fn run(ctx: &Context, performance: &mut Performance, frames: u32, busy: bool) -> bool {
        let mut soon = false;
        for _ in 0..frames {
            let mut output = ctx.run_ui(Default::default(), |ui| {
                performance.begin(ui.ctx(), Some(0.002));
                if busy {
                    ui.ctx().request_repaint();
                }
                performance.end(ui.ctx());
            });
            output.textures_delta.clear();
            let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
            soon = delay < std::time::Duration::from_secs(1);
        }
        soon
    }

    #[test]
    fn the_window_lets_the_app_rest_and_shows_the_report() {
        let theme = UiTheme::from_json_bytes(include_bytes!("../../../theme.json")).unwrap();
        let ctx = Context::default();
        egui_component::set_theme(&ctx, theme);
        let mut performance = Performance::new();
        assert!(run(&ctx, &mut performance, 40, true));
        // Coming to rest is enough for an update, however soon it is.
        performance.refreshed = f64::INFINITY;
        // The numbers settle and the scroll bar fades in, and then nothing is drawn.
        run(&ctx, &mut performance, 30, false);
        assert!(!run(&ctx, &mut performance, 1, false));
        assert!(
            performance.unprinted < 30,
            "the console has the last frames"
        );
        let report = performance.report.to_string();
        assert!(
            report.contains("CPU") && report.contains("2.00 ms"),
            "{report}"
        );
    }
}
