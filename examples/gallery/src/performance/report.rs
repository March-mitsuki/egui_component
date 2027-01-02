//! Adds frames up and turns them into the report that the window and the console show.
use std::{collections::HashMap, fmt};

use super::collect::{Collected, Cost};

/// What a frame's time goes to, in the order it happens.
pub const STAGES: [&str; 7] = [
    "UI",
    "This window",
    "Tessellation",
    "Texture upload",
    "Painting",
    "Other",
    "Waiting for the display",
];
pub const UI: usize = 0;
pub const THIS_WINDOW: usize = 1;
const TESSELLATION: usize = 2;
const UPLOAD: usize = 3;
const PAINTING: usize = 4;
const OTHER: usize = 5;
const WAITING: usize = 6;

/// One frame.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// Seconds to the next frame, if this one asked for it at once. Otherwise the app was
    /// resting, which is not slow.
    pub interval: Option<f64>,
    /// Seconds of work, without waiting for the display.
    pub cpu: f64,
    /// Seconds in each of [`STAGES`].
    pub stages: [f64; 7],
    pub collected: Collected,
    pub counts: Counts,
    /// What asked for the frame, such as `clock.rs:120`.
    pub causes: Vec<String>,
}

/// What egui handed to its backend in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Counts {
    pub passes: u32,
    pub shapes: usize,
    pub uploads: usize,
    pub uploaded_bytes: usize,
}

impl Frame {
    /// Fills in the stages that egui and its backend mark, from their scopes.
    pub fn stages_from_scopes(&mut self) {
        let total = |names: &[&str]| -> f64 {
            names
                .iter()
                .filter_map(|name| self.collected.scopes.get(name))
                .map(|cost| cost.total)
                .sum()
        };
        let upload = total(&[
            "egui_wgpu::renderer::Renderer::update_texture",
            "egui_glow::painter::Painter::set_texture",
        ]);
        let waiting = total(&["egui_wgpu::winit: get_current_texture"]);
        // On the Web textures are uploaded first, natively inside the painting.
        let with_upload = total(&["egui_wgpu::winit::Painter::paint_and_update_textures"]);
        let painting = if with_upload > 0.0 {
            with_upload - upload - waiting
        } else {
            total(&["egui_glow::painter::Painter::paint_primitives"])
        };
        self.stages[TESSELLATION] = total(&["egui::context::Context::tessellate"]);
        self.stages[UPLOAD] = upload;
        self.stages[PAINTING] = painting.max(0.0);
        self.stages[WAITING] = waiting;
        let known: f64 = self.stages[..OTHER].iter().sum();
        self.stages[OTHER] = (self.cpu - known).max(0.0);
    }
}

/// Frames added up.
#[derive(Clone, Debug, Default)]
pub struct Frames {
    count: u32,
    intervals: Vec<f64>,
    cpu: Vec<f64>,
    stages: [f64; 7],
    worst_stages: [f64; 7],
    scopes: HashMap<&'static str, Cost>,
    timed: u32,
    pixels: u64,
    passes: u32,
    shapes: usize,
    uploads: usize,
    uploaded_bytes: usize,
    causes: HashMap<String, u32>,
}

impl Frames {
    pub fn count(&self) -> u32 {
        self.count
    }

    pub fn add(&mut self, frame: &Frame) {
        self.count += 1;
        self.intervals.extend(frame.interval);
        self.cpu.push(frame.cpu);
        for (i, took) in frame.stages.into_iter().enumerate() {
            self.stages[i] += took;
            self.worst_stages[i] = self.worst_stages[i].max(took);
        }
        for (name, cost) in &frame.collected.scopes {
            *self.scopes.entry(name).or_default() += *cost;
        }
        self.timed += frame.collected.timed;
        self.pixels += frame.collected.pixels;
        self.passes += frame.counts.passes;
        self.shapes += frame.counts.shapes;
        self.uploads += frame.counts.uploads;
        self.uploaded_bytes += frame.counts.uploaded_bytes;
        for cause in &frame.causes {
            *self.causes.entry(cause.clone()).or_default() += 1;
        }
    }

    pub fn merge(&mut self, other: &Self) {
        self.count += other.count;
        self.intervals.extend(&other.intervals);
        self.cpu.extend(&other.cpu);
        for i in 0..STAGES.len() {
            self.stages[i] += other.stages[i];
            self.worst_stages[i] = self.worst_stages[i].max(other.worst_stages[i]);
        }
        for (name, cost) in &other.scopes {
            *self.scopes.entry(name).or_default() += *cost;
        }
        self.timed += other.timed;
        self.pixels += other.pixels;
        self.passes += other.passes;
        self.shapes += other.shapes;
        self.uploads += other.uploads;
        self.uploaded_bytes += other.uploaded_bytes;
        for (cause, count) in &other.causes {
            *self.causes.entry(cause.clone()).or_default() += count;
        }
    }

    /// Seconds the display gives a frame: what most took, but no more than at 60 Hz, so an
    /// app that is always slow is not taken for a slow display.
    pub fn budget(&self) -> f64 {
        percentiles(&self.intervals).map_or(1.0 / 60.0, |[median, ..]| {
            median.clamp(1.0 / 500.0, 1.0 / 60.0)
        })
    }
}

/// The median, the 95th percentile and the largest.
fn percentiles(values: &[f64]) -> Option<[f64; 3]> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let last = sorted.len().checked_sub(1)?;
    Some([0.5, 0.95, 1.0].map(|part| sorted[(last as f64 * part).round() as usize]))
}

fn ms(seconds: f64) -> String {
    format!("{:.2} ms", seconds * 1e3)
}

fn bytes(bytes: f64) -> String {
    if bytes < 1e6 {
        format!("{:.1} kB", bytes / 1e3)
    } else {
        format!("{:.1} MB", bytes / 1e6)
    }
}

/// What the report says about the machine and the moment, besides the frames.
#[derive(Clone, Debug, Default)]
pub struct Surroundings {
    /// Seconds that timing one scope takes.
    pub cost_of_timing: f64,
    /// What all of egui's textures take.
    pub texture_bytes: usize,
    pub textures: usize,
    pub stall: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    pub title: String,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub title: &'static str,
    pub columns: Vec<&'static str>,
    pub rows: Vec<(String, Vec<String>)>,
}

impl Section {
    fn new(title: &'static str, columns: &[&'static str]) -> Self {
        Self {
            title,
            columns: columns.to_vec(),
            rows: vec![],
        }
    }

    fn row(&mut self, label: impl Into<String>, values: impl IntoIterator<Item = String>) {
        self.rows.push((label.into(), values.into_iter().collect()));
    }
}

/// "Debug build" or "Release build": numbers of the first say little.
pub fn build() -> &'static str {
    if cfg!(debug_assertions) {
        "Debug build"
    } else {
        "Release build"
    }
}

impl Report {
    pub fn new(frames: &Frames, around: &Surroundings) -> Self {
        let n = f64::from(frames.count.max(1));
        let budget = frames.budget();
        let title = format!(
            "{}, {} frames, {:.0} Hz ({} a frame)",
            build(),
            frames.count,
            1.0 / budget,
            ms(budget)
        );
        let mut sections = vec![];

        let mut section = Section::new("Frames", &["median", "95%", "worst"]);
        for (label, values) in [("Interval", &frames.intervals), ("CPU", &frames.cpu)] {
            if let Some(values) = percentiles(values) {
                section.row(label, values.map(ms));
            }
        }
        let late = frames.intervals.iter().filter(|i| **i > budget * 1.5);
        let (late, all) = (late.count(), frames.intervals.len());
        if all > 0 {
            let part = late as f64 / all as f64 * 100.0;
            section.row("Late frames", [format!("{late} of {all} ({part:.1}%)")]);
        }
        sections.push(section);

        let mut section = Section::new("Stages", &["a frame", "worst"]);
        for (i, label) in STAGES.into_iter().enumerate() {
            if frames.worst_stages[i] > 0.0 {
                section.row(
                    label,
                    [frames.stages[i] / n, frames.worst_stages[i]].map(ms),
                );
            }
        }
        sections.push(section);

        let cost = |name| frames.scopes.get(name).copied().unwrap_or_default();
        let shown = cost("egui_component::vector::canvas::VectorCanvas::show");
        if shown.calls > 0 {
            let drawn = cost("egui_component::vector::render::rasterize");
            let mut section = Section::new("Path animation", &["a frame"]);
            section.row("Canvases", [format!("{:.1}", f64::from(shown.calls) / n)]);
            section.row("Drawn anew", [format!("{:.1}", f64::from(drawn.calls) / n)]);
            section.row("Pixels", [format!("{:.0}", frames.pixels as f64 / n)]);
            section.row("Rasterizing", [ms(drawn.total / n)]);
            section.row("With geometry", [ms(shown.total / n)]);
            sections.push(section);
        }

        let mut scopes: Vec<_> = frames.scopes.iter().collect();
        scopes.sort_by(|a, b| b.1.own.total_cmp(&a.1.own).then(a.0.cmp(b.0)));
        for (title, ours) in [("egui_component", true), ("egui and its backend", false)] {
            let mut section = Section::new(title, &["own, a frame", "calls"]);
            let waiting = |name: &str| name.ends_with(": get_current_texture");
            let scopes = scopes
                .iter()
                .filter(|(name, _)| name.starts_with("egui_component::") == ours && !waiting(name))
                .take(8);
            for (name, cost) in scopes {
                let name = name.strip_prefix("egui_component::").unwrap_or(name);
                let calls = format!("{:.1}", f64::from(cost.calls) / n);
                section.row(name, [ms(cost.own / n), calls]);
            }
            if !section.rows.is_empty() {
                sections.push(section);
            }
        }

        let mut section = Section::new("Load", &["a frame"]);
        section.row("Passes", [format!("{:.2}", f64::from(frames.passes) / n)]);
        section.row("Shapes", [format!("{:.0}", frames.shapes as f64 / n)]);
        let uploads = frames.uploads as f64 / n;
        let uploaded = bytes(frames.uploaded_bytes as f64 / n);
        section.row("Texture uploads", [format!("{uploads:.1}, {uploaded}")]);
        section.row(
            "All textures",
            [format!(
                "{}, {}",
                around.textures,
                bytes(around.texture_bytes as f64)
            )],
        );
        let timed = f64::from(frames.timed) / n;
        section.row(
            "Measuring, estimated",
            [format!(
                "{timed:.0} scopes, {}",
                ms(timed * around.cost_of_timing)
            )],
        );
        sections.push(section);

        let mut causes: Vec<_> = frames.causes.iter().collect();
        causes.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        let mut section = Section::new("Why it repaints", &["requests"]);
        for (cause, count) in causes.into_iter().take(6) {
            section.row(cause, [count.to_string()]);
        }
        if !section.rows.is_empty() {
            sections.push(section);
        }

        if let Some(stall) = &around.stall {
            let mut section = Section::new("Latest stall", &[]);
            section.row(stall, []);
            sections.push(section);
        }
        Self { title, sections }
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.title)?;
        let rows = self.sections.iter().flat_map(|section| &section.rows);
        let widest = rows
            .filter(|(_, values)| !values.is_empty())
            .map(|(label, _)| label.chars().count())
            .max()
            .unwrap_or(0);
        for section in &self.sections {
            write!(f, "\n\n{:<widest$}", section.title)?;
            for column in &section.columns {
                write!(f, "  {column:>12}")?;
            }
            for (label, values) in &section.rows {
                write!(f, "\n{label:<widest$}")?;
                for value in values {
                    write!(f, "  {value:>12}")?;
                }
            }
        }
        Ok(())
    }
}

/// A frame that took long enough to notice, and what took most of it.
pub fn stall(frame: &Frame) -> Option<String> {
    let interval = frame.interval.unwrap_or(0.0);
    if frame.cpu < 0.05 && interval < 0.1 {
        return None;
    }
    let mut stages: Vec<_> = STAGES.into_iter().zip(frame.stages).collect();
    stages.sort_by(|a, b| b.1.total_cmp(&a.1));
    let stages: Vec<_> = stages[..2]
        .iter()
        .map(|(name, took)| format!("{name} {}", ms(*took)))
        .collect();
    let mut scopes: Vec<_> = frame.collected.scopes.iter().collect();
    scopes.sort_by(|a, b| b.1.own.total_cmp(&a.1.own).then(a.0.cmp(b.0)));
    let scopes: Vec<_> = scopes
        .into_iter()
        .take(3)
        .map(|(name, cost)| format!("{name} {}", ms(cost.own)))
        .collect();
    Some(format!(
        "{} until the next frame, {} of CPU. Stages: {}. Scopes: {}.",
        ms(interval),
        ms(frame.cpu),
        stages.join(", "),
        scopes.join(", ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(interval: f64, cpu: f64) -> Frame {
        let cost = |total| Cost {
            total,
            own: total,
            calls: 1,
        };
        let mut frame = Frame {
            interval: Some(interval),
            cpu,
            stages: [cpu / 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            collected: Collected {
                scopes: HashMap::from([
                    ("egui::context::Context::tessellate", cost(cpu / 10.0)),
                    (
                        "egui_component::vector::canvas::VectorCanvas::show",
                        cost(cpu / 20.0),
                    ),
                    (
                        "egui_component::vector::render::rasterize",
                        cost(cpu / 40.0),
                    ),
                ]),
                timed: 3,
                pixels: 1200,
            },
            counts: Counts {
                passes: 1,
                shapes: 10,
                uploads: 1,
                uploaded_bytes: 4800,
            },
            causes: vec!["clock.rs:1".to_owned()],
        };
        frame.stages_from_scopes();
        frame
    }

    fn value<'a>(report: &'a Report, section: &str, row: &str) -> &'a [String] {
        let section = report.sections.iter().find(|s| s.title == section);
        let rows = &section.expect("the section").rows;
        &rows
            .iter()
            .find(|(label, _)| label == row)
            .expect("the row")
            .1
    }

    #[test]
    fn a_report_says_where_the_time_goes() {
        let mut frames = Frames::default();
        for _ in 0..19 {
            frames.add(&frame(1.0 / 60.0, 0.002));
        }
        frames.add(&frame(0.05, 0.040));
        let report = Report::new(&frames, &Surroundings::default());
        assert!(
            report.title.contains("20 frames, 60 Hz"),
            "{}",
            report.title
        );
        assert_eq!(value(&report, "Frames", "Interval")[2], "50.00 ms");
        assert_eq!(value(&report, "Frames", "CPU")[0], "2.00 ms");
        assert_eq!(value(&report, "Frames", "Late frames"), ["1 of 20 (5.0%)"]);
        assert_eq!(value(&report, "Stages", "UI"), ["1.95 ms", "20.00 ms"]);
        // What no scope covers is not lost.
        assert_eq!(value(&report, "Stages", "Other")[1], "16.00 ms");
        assert_eq!(value(&report, "Path animation", "Pixels"), ["1200"]);
        assert_eq!(value(&report, "Why it repaints", "clock.rs:1"), ["20"]);
        // The console has every value of the window.
        let text = report.to_string();
        for (label, values) in report.sections.iter().flat_map(|s| &s.rows) {
            assert!(text.contains(label) && values.iter().all(|v| text.contains(v)));
        }
    }

    #[test]
    fn parts_merged_are_the_same_as_the_whole() {
        let all: Vec<_> = (1..=9).map(|i| frame(0.016, f64::from(i) * 1e-3)).collect();
        let sum = |frames: &[Frame]| {
            let mut sum = Frames::default();
            frames.iter().for_each(|frame| sum.add(frame));
            sum
        };
        let mut merged = sum(&all[..4]);
        merged.merge(&sum(&all[4..]));
        let around = Surroundings::default();
        assert_eq!(
            Report::new(&merged, &around),
            Report::new(&sum(&all), &around)
        );
    }

    #[test]
    fn a_slow_app_is_not_taken_for_a_slow_display() {
        let mut frames = Frames::default();
        for _ in 0..10 {
            frames.add(&frame(1.0 / 30.0, 0.03));
        }
        let report = Report::new(&frames, &Surroundings::default());
        assert_eq!(
            value(&report, "Frames", "Late frames"),
            ["10 of 10 (100.0%)"]
        );
        let mut frames = Frames::default();
        for _ in 0..10 {
            frames.add(&frame(1.0 / 144.0, 0.003));
        }
        assert!((frames.budget() - 1.0 / 144.0).abs() < 1e-9);
    }

    #[test]
    fn only_a_long_frame_is_a_stall() {
        assert_eq!(stall(&frame(0.033, 0.03)), None);
        let text = stall(&frame(0.12, 0.11)).unwrap();
        assert!(
            text.contains("120.00 ms until") && text.contains("UI 55.00 ms"),
            "{text}"
        );
    }
}
