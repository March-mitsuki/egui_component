//! A dashboard from five crates that share one state: controls from egui_component,
//! panels from egcpkg_grid_layout, dragging from egcpkg_dnd, a chat from
//! egcpkg_message_scroll, and a chart from egui_plot, a library by other authors.
//!
//! Drag a metric onto the chart, flip its switch, or name it in the chat.
use crate::demos::with_state;
use eframe::egui::{Align, Id, Layout as Direction, Margin, Response, Ui, vec2};
use egcpkg_dnd::{draggable::Draggable, droppable::Droppable};
use egcpkg_grid_layout::{GridItem, GridLayout, Layout, Placement, handle};
use egcpkg_message_scroll::{
    bubble::{self, Bubble},
    composer::Composer,
    message::{self, Message},
    message_scroll::{self, MessageScroll},
};
use egui_component::{
    components::{
        badge::{Badge, BadgeStyle},
        card::{Card, CardStyle},
        segmented_control::SegmentedControl,
        switch::Switch,
        text::{Text, TextStyle},
    },
    font::FontWeight,
    theme,
};
use egui_plot::{Line, Plot, PlotPoints};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    Cpu,
    Memory,
    Network,
}
impl Metric {
    pub const ALL: [Self; 3] = [Self::Cpu, Self::Memory, Self::Network];
    pub fn name(self) -> &'static str {
        match self {
            Self::Cpu => "CPU",
            Self::Memory => "Memory",
            Self::Network => "Network",
        }
    }
    fn scale(self, ui: &Ui) -> theme::Color {
        let colors = theme::current(ui).colors;
        match self {
            Self::Cpu => colors.primary,
            Self::Memory => colors.green,
            Self::Network => colors.orange,
        }
    }
    /// How much of it was in use `minutes` ago, in percent. Made up.
    fn at(self, minutes: f64) -> f64 {
        let wave = |every: f64| (minutes / every).sin();
        match self {
            Self::Cpu => 48.0 + 22.0 * wave(5.0) + 9.0 * wave(1.3),
            Self::Memory => 66.0 - 0.3 * minutes + 5.0 * wave(3.1),
            Self::Network => 26.0 + 16.0 * wave(2.2) * wave(7.0),
        }
    }
}

#[derive(Clone)]
struct State {
    layout: Layout,
    /// The metrics on the chart.
    shown: Vec<Metric>,
    /// How far back the chart goes.
    minutes: u32,
    /// Whether each message is the reader's own, and its text.
    messages: Vec<(bool, String)>,
    draft: String,
}
impl Default for State {
    fn default() -> Self {
        let hint = "Drag a metric onto the chart, or write its name here.";
        Self {
            layout: Layout::new()
                .with("chart", Placement::new(0, 0, 8, 7))
                .with("metrics", Placement::new(8, 0, 4, 7))
                .with("chat", Placement::new(0, 7, 12, 6)),
            shown: vec![Metric::Cpu],
            minutes: 30,
            messages: vec![(false, hint.into())],
            draft: String::new(),
        }
    }
}
impl State {
    /// Puts `metric` on the chart or takes it off, and says so in the chat.
    fn set_shown(&mut self, metric: Metric, shown: bool) {
        if self.shown.contains(&metric) == shown {
            return;
        }
        let done = if shown {
            self.shown.push(metric);
            "is on the chart"
        } else {
            self.shown.retain(|m| *m != metric);
            "is off the chart"
        };
        let message = format!("{} {done}.", metric.name());
        self.messages.push((false, message));
    }
    fn send(&mut self) {
        let text = std::mem::take(&mut self.draft);
        let words = text.to_lowercase();
        self.messages.push((true, text));
        for metric in Metric::ALL {
            if words.contains(&metric.name().to_lowercase()) {
                self.set_shown(metric, true);
            }
        }
    }
}

pub fn preview(ui: &mut Ui) {
    // Keeps the state between frames, as your app would.
    with_state(ui, State::default(), show);
}

fn show(ui: &mut Ui, state: &mut State) {
    let mut layout = std::mem::take(&mut state.layout);
    GridLayout::new(Id::unique("mixed-dashboard"), &mut layout).show(ui, |ui| {
        panel(ui, "chart", "Usage", |ui| chart(ui, state));
        panel(ui, "metrics", "Metrics", |ui| metrics(ui, state));
        panel(ui, "chat", "Chat", |ui| chat(ui, state));
    });
    state.layout = layout;
}

/// A card in the grid, moved by its title.
fn panel(ui: &mut Ui, key: &str, title: &str, content: impl FnOnce(&mut Ui)) {
    GridItem::new(key).min_size(3, 4).show(ui, |ui| {
        let mut style = CardStyle::builder().build(ui);
        style.frame = style.frame.inner_margin(Margin::symmetric(12, 10));
        Card::new().style(style).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            let mut text = TextStyle::builder().build(ui);
            text.font.weight = FontWeight::SemiBold;
            handle(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(Text::new(title).style(text));
            });
            content(ui);
        });
    });
}

/// A chart that takes the metrics dropped on it.
fn chart(ui: &mut Ui, state: &mut State) {
    let choices = [(10, "10 min"), (30, "30 min"), (60, "1 hour")];
    ui.add(SegmentedControl::new(&mut state.minutes, choices));
    let r = Droppable::new()
        .group("metrics")
        .show::<Metric, _>(ui, |ui| plot(ui, &state.shown, state.minutes));
    if let Some(dropped) = r.dropped {
        state.set_shown(*dropped.payload, true);
    }
}

/// `egui_plot` takes its colors from egui, not from the theme, so hand them over.
pub fn plot(ui: &mut Ui, shown: &[Metric], minutes: u32) -> Response {
    let colors = theme::current(ui).colors;
    let lines: Vec<_> = shown.iter().map(|m| (*m, m.scale(ui).l5)).collect();
    ui.scope(|ui| {
        ui.visuals_mut().override_text_color = Some(colors.fg.subtle);
        Plot::new("usage")
            .height(ui.available_height().max(120.0))
            .show_background(false)
            .grid_color(colors.gray.l3)
            .include_y(0.0)
            .include_y(100.0)
            // Room for "100%" from the first frame on.
            .y_axis_min_width(40.0)
            .y_axis_formatter(|mark, _| format!("{}%", mark.value))
            .x_axis_formatter(|mark, _| format!("{} min", mark.value))
            // The page scrolls and the panel moves: the chart stays put.
            .allow_drag(false)
            .allow_scroll(false)
            .allow_zoom(false)
            .show(ui, |chart| {
                for (metric, color) in lines {
                    let points: PlotPoints<'_> = (0..=minutes * 4)
                        .map(|i| f64::from(i) / 4.0)
                        .map(|ago| [-ago, metric.at(ago)])
                        .collect();
                    chart.line(Line::new(metric.name(), points).color(color).width(2.0));
                }
            })
            .response
    })
    .inner
}

/// Each metric can be dragged by its badge. The switch does the same from the keyboard.
fn metrics(ui: &mut Ui, state: &mut State) {
    for metric in Metric::ALL {
        ui.horizontal(|ui| {
            Draggable::new(Id::unique(("metric", metric.name())), metric)
                .group("metrics")
                .show(ui, |ui| {
                    let color = metric.scale(ui);
                    let style = BadgeStyle::builder().color(color).build(ui);
                    ui.add(Badge::new(metric.name()).style(style));
                });
            ui.with_layout(Direction::right_to_left(Align::Center), |ui| {
                let mut shown = state.shown.contains(&metric);
                let switch = Switch::new(&mut shown).aria_label(metric.name());
                if ui.add(switch).changed() {
                    state.set_shown(metric, shown);
                }
                ui.add(Text::new(format!("{:.0}%", metric.at(0.0))));
            });
        });
    }
}

fn chat(ui: &mut Ui, state: &mut State) {
    ui.allocate_ui(vec2(ui.available_width(), ui.available_height()), |ui| {
        MessageScroll::new("mixed-chat").show(ui, |ui, part| match part {
            message_scroll::Part::Body => {
                for (i, (mine, text)) in state.messages.iter().enumerate() {
                    message(ui, i, *mine, text);
                }
            }
            message_scroll::Part::Footer => {
                let composer = Composer::new("composer", &mut state.draft);
                if composer.hint_text("Show memory").show(ui, |_| {}).sent {
                    state.send();
                }
            }
            _ => {}
        });
    });
}

fn message(ui: &mut Ui, i: usize, mine: bool, text: &str) {
    Message::new(i).mine(mine).show(ui, |ui, part| {
        if part == message::Part::Content {
            Bubble::new(i).mine(mine).show(ui, |ui, part| {
                if part == bubble::Part::Content {
                    ui.add(Text::new(text));
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape};

    /// Draws the dashboard, and tells where each text is.
    fn frame(ctx: &Context, state: &mut State, events: Vec<Event>) -> Vec<(String, Rect)> {
        let input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(720.0, 700.0))),
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| show(ui, state));
        fn collect(shape: &Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                Shape::Text(t) => out.push((t.galley.text().into(), t.visual_bounding_rect())),
                Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
                _ => {}
            }
        }
        let mut texts = vec![];
        output
            .shapes
            .iter()
            .for_each(|s| collect(&s.shape, &mut texts));
        output.drop_without_applying_deltas();
        texts
    }

    #[test]
    fn a_metric_dragged_onto_the_chart_is_drawn_and_told_in_the_chat() {
        let ctx = Context::default();
        egui_component::set_theme(&ctx, crate::theme());
        egui_extras::install_image_loaders(&ctx);
        let mut state = State::default();
        frame(&ctx, &mut state, vec![]);
        let texts = frame(&ctx, &mut state, vec![]);
        let at = |text: &str| {
            let found = texts.iter().find(|(t, _)| t == text);
            found.unwrap_or_else(|| panic!("no `{text}`")).1.center()
        };
        let (from, to) = (at("Memory"), at("Usage") + vec2(120.0, 150.0));
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let press = vec![Event::PointerMoved(from), button(from, true)];
        frame(&ctx, &mut state, press);
        for step in 1..=10 {
            let pos = from + (to - from) * (step as f32 / 10.0);
            frame(&ctx, &mut state, vec![Event::PointerMoved(pos)]);
        }
        frame(&ctx, &mut state, vec![button(to, false)]);
        frame(&ctx, &mut state, vec![]);
        assert_eq!(state.shown, [Metric::Cpu, Metric::Memory]);
        assert_eq!(state.messages.last().unwrap().1, "Memory is on the chart.");
        // The panels stayed where they were: only the badge moved.
        assert_eq!(state.layout, State::default().layout);
    }

    #[test]
    fn a_metric_named_in_the_chat_is_drawn() {
        let mut state = State {
            draft: "Show network".into(),
            ..Default::default()
        };
        state.send();
        assert_eq!(state.shown, [Metric::Cpu, Metric::Network]);
        assert_eq!(state.draft, "");
    }
}
