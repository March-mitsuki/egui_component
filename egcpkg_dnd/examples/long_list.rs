//! A list far taller than the window, in a scroll area: hold a dragged item near the top
//! or bottom edge and the list scrolls toward it. Runs without the `ecml` feature.
#[path = "shared/cjk_font.rs"]
mod cjk_font;
use egcpkg_dnd::{draggable, sortable};
use egui::{Id, Ui};
use egui_component::theme::{Theme, UiTheme};

const SIZE: [f32; 2] = [360.0, 480.0];

struct State {
    tasks: Vec<String>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            tasks: (1..=60).map(|n| format!("Task {n}")).collect(),
        }
    }
}

/// Draws the list in a scroll area, and applies a drop.
fn show(ui: &mut Ui, theme: &Theme, state: &mut State) {
    ui.label("Drag a task near the top or bottom edge to scroll.");
    let moved = egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            sortable::render::<usize, _>(
                ui,
                Id::unique("tasks"),
                sortable::Style::new(theme),
                sortable::Options::default(),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for (index, task) in state.tasks.iter().enumerate() {
                        draggable::render(
                            ui,
                            Id::unique(("task", task)),
                            index,
                            draggable::Style::new(theme),
                            draggable::Options::default(),
                            |ui| {
                                item_frame(theme).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(task);
                                })
                            },
                        );
                    }
                },
            )
            .moved
        })
        .inner;
    if let Some(m) = moved {
        sortable::move_within(&mut state.tasks, *m.payload, m.index);
    }
}

/// An item: a bar with rounded corners, matching the draggable's shadow.
fn item_frame(theme: &Theme) -> egui::Frame {
    egui::Frame::new()
        .fill(theme.colors.bg.base)
        .stroke(egui::Stroke::new(1.0, theme.colors.gray.border()))
        .corner_radius(theme.corner_radius.md as u8)
        .inner_margin(egui::Margin::symmetric(10, 8))
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap()
}

fn main() -> eframe::Result {
    let mut state = State::default();
    let ui_theme = theme();
    eframe::run_ui_native(
        "egcpkg_dnd: a long list",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size(SIZE),
            ..Default::default()
        },
        move |ui, _frame| {
            cjk_font::apply(ui.ctx());
            let theme = if ui.visuals().dark_mode {
                &ui_theme.dark
            } else {
                &ui_theme.light
            };
            ui.ctx()
                .global_style_mut(|style| style.visuals.panel_fill = theme.colors.bg.base);
            egui::CentralPanel::default().show(ui, |ui| show(ui, theme, &mut state));
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput};

    fn frame(
        ctx: &egui::Context,
        state: &mut State,
        events: Vec<Event>,
    ) -> Vec<(String, egui::Rect)> {
        let theme = theme();
        cjk_font::apply(ctx);
        let output = ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, SIZE.into())),
                ..Default::default()
            },
            |ui| show(ui, &theme.dark, state),
        );
        fn collect(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(text) => out.push((
                    text.galley.text().to_owned(),
                    text.galley.rect.translate(text.pos.to_vec2()),
                )),
                egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
                _ => {}
            }
        }
        let mut texts = vec![];
        for clipped in &output.shapes {
            // Only what is visible: the scroll area clips the rest.
            if clipped.clip_rect.is_positive() {
                let mut found = vec![];
                collect(&clipped.shape, &mut found);
                texts.extend(
                    found
                        .into_iter()
                        .filter(|(_, rect)| clipped.clip_rect.contains(rect.center())),
                );
            }
        }
        output.drop_without_applying_deltas();
        texts
    }
    fn at(texts: &[(String, egui::Rect)], text: &str) -> Option<Pos2> {
        texts
            .iter()
            .find(|(t, _)| t == text)
            .map(|(_, rect)| rect.center())
    }
    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }
    /// Presses at `from`, moves to `to` in steps, and holds there for `frames` frames.
    fn hold(ctx: &egui::Context, state: &mut State, from: Pos2, to: Pos2, frames: usize) {
        frame(
            ctx,
            state,
            vec![Event::PointerMoved(from), button(from, true)],
        );
        for step in 1..=10 {
            let pos = from + (to - from) * (step as f32 / 10.0);
            frame(ctx, state, vec![Event::PointerMoved(pos)]);
        }
        for _ in 0..frames {
            frame(ctx, state, vec![]);
        }
    }

    #[test]
    fn holding_an_item_at_the_bottom_edge_scrolls_down_and_drops_it_there() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let rest = frame(&ctx, &mut state, vec![]);
        assert!(at(&rest, "Task 40").is_none(), "Task 40 starts out of view");
        let from = at(&rest, "Task 1").unwrap();
        let bottom = Pos2::new(from.x, SIZE[1] - 12.0);
        hold(&ctx, &mut state, from, bottom, 120);
        let scrolled = frame(&ctx, &mut state, vec![]);
        assert!(at(&scrolled, "Task 2").is_none(), "the top scrolled away");
        assert!(at(&scrolled, "Task 40").is_some(), "the list scrolled down");

        frame(&ctx, &mut state, vec![button(bottom, false)]);
        frame(&ctx, &mut state, vec![]);
        let index = state.tasks.iter().position(|t| t == "Task 1").unwrap();
        assert!(index > 30, "Task 1 dropped far down, at {index}");
    }

    #[test]
    fn holding_an_item_at_the_top_edge_scrolls_back_up() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let rest = frame(&ctx, &mut state, vec![]);
        let from = at(&rest, "Task 1").unwrap();
        let bottom = Pos2::new(from.x, SIZE[1] - 12.0);
        hold(&ctx, &mut state, from, bottom, 120);
        assert!(at(&frame(&ctx, &mut state, vec![]), "Task 2").is_none());
        // The top of the view is just under the hint above the list.
        let top = Pos2::new(from.x, from.y - 4.0);
        for step in 1..=10 {
            let pos = bottom + (top - bottom) * (step as f32 / 10.0);
            frame(&ctx, &mut state, vec![Event::PointerMoved(pos)]);
        }
        // Less deep into the edge than at the bottom, so slower: give it time.
        for _ in 0..300 {
            frame(&ctx, &mut state, vec![]);
        }
        assert!(at(&frame(&ctx, &mut state, vec![]), "Task 2").is_some());
        frame(&ctx, &mut state, vec![button(top, false)]);
        frame(&ctx, &mut state, vec![]);
        assert_eq!(state.tasks[0], "Task 1", "dropped back at the top");
    }

    #[test]
    fn holding_an_item_mid_view_does_not_scroll() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let rest = frame(&ctx, &mut state, vec![]);
        let from = at(&rest, "Task 1").unwrap();
        let middle = Pos2::new(from.x, SIZE[1] / 2.0);
        hold(&ctx, &mut state, from, middle, 60);
        let held = frame(&ctx, &mut state, vec![]);
        assert!(at(&held, "Task 2").is_some(), "the list stayed at the top");
        frame(&ctx, &mut state, vec![button(middle, false)]);
    }
}
