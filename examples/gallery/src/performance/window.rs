//! The window: a graph of the last frames over the report.
use eframe::egui::{self, Align, Context, Layout, Rect, Sense, Ui, UiBuilder, pos2, vec2};
use egui_component::{
    components::{
        badge::{Badge, BadgeStyle},
        button::{Button, ButtonStyle},
        segmented_control::SegmentedControl,
        text::{Text, TextStyle},
        window::Window,
    },
    font::{Font, FontWeight},
    theme::{self, BadgeVariant, ButtonSize, ButtonVariant},
};

use super::{GRAPH, Performance, RECORDING, Report, collect, report};

const WIDTH: f32 = 440.0;
const HEIGHT: f32 = 480.0;
const TEXT: f32 = 12.5;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// The last seconds.
    Live,
    /// What was recorded last.
    Recorded,
}

pub fn show(performance: &mut Performance, ctx: &Context) {
    let mut open = performance.open;
    let screen = ctx.content_rect();
    let size = vec2(WIDTH, HEIGHT).min(screen.size() - vec2(16.0, 96.0));
    Window::new("Performance")
        .id(egui::Id::unique("performance"))
        .open(&mut open)
        .default_pos(screen.max - size - vec2(8.0, 8.0))
        .min_width(size.x)
        .min_height(size.y)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .inner_margin(egui::Margin::symmetric(14, 8))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    graph(ui, performance);
                    controls(ui, performance);
                    let report = match (performance.view, &performance.recorded) {
                        (View::Recorded, Some(recorded)) => recorded,
                        _ => &performance.report,
                    };
                    draw_report(ui, report);
                });
        });
    performance.open = open;
}

fn controls(ui: &mut Ui, performance: &mut Performance) {
    ui.horizontal(|ui| {
        let style = ButtonStyle::builder()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Sm)
            .build(ui);
        let left = performance.recording.as_ref().map(|recording| {
            (recording.start + RECORDING - collect::now())
                .max(0.0)
                .ceil()
        });
        let label = match left {
            Some(left) => format!("Recording, {left:.0} s left"),
            None => format!("Record {RECORDING:.0} s"),
        };
        let record = Button::new(label).style(style.clone());
        if ui.add_enabled(left.is_none(), record).clicked() {
            performance.record();
        }
        if ui.add(Button::new("Copy").style(style)).clicked() {
            let report = match (performance.view, &performance.recorded) {
                (View::Recorded, Some(recorded)) => recorded,
                _ => &performance.report,
            };
            ui.ctx().copy_text(report.to_string());
        }
        if performance.recorded.is_some() {
            let views = [(View::Live, "Live"), (View::Recorded, "Recorded")];
            ui.add(SegmentedControl::new(&mut performance.view, views));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let builder = BadgeStyle::builder().variant(BadgeVariant::Surface);
            let colors = theme::current(ui).colors;
            let color = if cfg!(debug_assertions) {
                colors.red
            } else {
                colors.green
            };
            let style = builder.color(color).build(ui);
            ui.add(Badge::new(report::build()).style(style));
        });
    });
}

/// A bar for each frame: its CPU time, over the time to the next one.
fn graph(ui: &mut Ui, performance: &Performance) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::hover());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Image, true, "Time of the last frames")
    });
    let colors = theme::current(ui).colors;
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, colors.gray.l0);
    // The line for the time the display gives a frame is half way up.
    let height = |seconds: f64| {
        let part = (seconds / (performance.budget * 2.0)).clamp(0.0, 1.0);
        rect.height() * part as f32
    };
    let width = rect.width() / GRAPH as f32;
    let first = GRAPH - performance.graph.len();
    for (i, (interval, cpu)) in performance.graph.iter().enumerate() {
        let left = rect.left() + (first + i) as f32 * width;
        let bar = |seconds: f64| {
            Rect::from_min_max(
                pos2(left, rect.bottom() - height(seconds)),
                pos2(left + width, rect.bottom()),
            )
        };
        if let Some(interval) = *interval {
            let late = interval > performance.budget * 1.5;
            let color = if late { colors.red.l4 } else { colors.gray.l2 };
            painter.rect_filled(bar(interval), 0.0, color);
        }
        painter.rect_filled(bar(*cpu), 0.0, colors.primary.l6);
    }
    painter.hline(
        rect.x_range(),
        rect.bottom() - height(performance.budget),
        egui::Stroke::new(1.0, colors.fg.subtle),
    );
}

fn draw_report(ui: &mut Ui, report: &Report) {
    let base = TextStyle {
        font: Font::new(TEXT, FontWeight::Regular),
        ..TextStyle::builder().build(ui)
    };
    let subtle = TextStyle {
        color: theme::current(ui).colors.fg.subtle,
        ..base.clone()
    };
    let heading = TextStyle {
        font: Font::new(TEXT, FontWeight::SemiBold),
        ..base.clone()
    };
    ui.add(Text::new(&report.title).style(subtle.clone()));
    for section in &report.sections {
        ui.separator();
        let columns = section.columns.iter().map(|column| (*column).to_owned());
        row(
            ui,
            section.title,
            &columns.collect::<Vec<_>>(),
            &heading,
            &subtle,
        );
        for (label, values) in &section.rows {
            if values.is_empty() {
                ui.add(Text::new(label).style(base.clone()));
            } else {
                row(ui, label, values, &base, &base);
            }
        }
    }
}

/// A label with values at the right, each in a column of its own.
fn row(ui: &mut Ui, label: &str, values: &[String], label_style: &TextStyle, style: &TextStyle) {
    const COLUMN: f32 = 84.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    // A single value may be a few words, so it gets more room.
    let columns = match values.len() {
        1 => COLUMN * 2.0,
        n => COLUMN * n as f32,
    };
    let split = rect.right() - columns;
    let cell = |ui: &mut Ui, rect: Rect, layout: Layout, text: &str, style: &TextStyle| {
        ui.scope_builder(UiBuilder::new().max_rect(rect).layout(layout), |ui| {
            let style = TextStyle {
                truncate: true,
                ..style.clone()
            };
            ui.add(Text::new(text).style(style));
        });
    };
    let left = Rect::from_min_max(rect.min, pos2(split - 8.0, rect.bottom()));
    cell(
        ui,
        left,
        Layout::left_to_right(Align::Center),
        label,
        label_style,
    );
    let width = columns / values.len().max(1) as f32;
    for (i, value) in values.iter().enumerate() {
        let min = pos2(split + width * i as f32, rect.top());
        let rect = Rect::from_min_size(min, vec2(width, rect.height()));
        cell(ui, rect, Layout::right_to_left(Align::Center), value, style);
    }
}
