//! A list far taller than the window, in a scroll area: hold a dragged item near the top
//! or bottom edge and the list scrolls toward it. Runs without the `ecml` feature.
#[path = "shared/cjk_font.rs"]
mod cjk_font;
use egcpkg_dnd::sortable;
use egui::{Id, Ui};
use egui_component::{
    components::{
        card::{Card, CardStyle},
        scroll_area::ScrollArea,
        text::Text,
    },
    theme::{CardSize, UiTheme},
};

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
fn show(ui: &mut Ui, state: &mut State) {
    ui.add(Text::new(
        "Drag a task near the top or bottom edge to scroll.",
    ));
    let moved = ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            sortable::Sortable::new(Id::unique("tasks"))
                .show::<usize, _>(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    for (index, task) in state.tasks.iter().enumerate() {
                        sortable::SortableItem::new(Id::unique(("task", task)), index).show(
                            ui,
                            |ui| {
                                item_card(ui).show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.add(Text::new(task));
                                })
                            },
                        );
                    }
                })
                .moved
        })
        .inner;
    if let Some(m) = moved {
        sortable::move_within(&mut state.tasks, *m.payload, m.index);
    }
}

/// An item: a small card, with the draggable's shadow around it.
fn item_card(ui: &Ui) -> Card {
    let mut style = CardStyle::builder().size(CardSize::Sm).build(ui);
    style.frame = style.frame.inner_margin(egui::Margin::symmetric(10, 8));
    Card::new().style(style)
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("theme.json")).unwrap()
}

fn main() -> eframe::Result {
    let mut state = State::default();
    let mut ui_theme = Some(theme());
    eframe::run_ui_native(
        "egcpkg_dnd: a long list",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size(SIZE),
            ..Default::default()
        },
        move |ui, _frame| {
            if let Some(theme) = ui_theme.take() {
                cjk_font::install(ui.ctx());
                egui_component::set_theme(ui.ctx(), theme);
            }
            let theme = &egui_component::theme::current(ui);
            ui.ctx()
                .global_style_mut(|style| style.visuals.panel_fill = theme.colors.bg.base);
            egui::CentralPanel::default().show(ui, |ui| show(ui, &mut state));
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
        egui_component::set_theme(ctx, theme());
        cjk_font::install(ctx);
        let output = ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, SIZE.into())),
                ..Default::default()
            },
            |ui| show(ui, state),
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
        assert!(at(&rest, "Task 35").is_none(), "Task 35 starts out of view");
        let from = at(&rest, "Task 1").unwrap();
        let bottom = Pos2::new(from.x, SIZE[1] - 12.0);
        hold(&ctx, &mut state, from, bottom, 120);
        let scrolled = frame(&ctx, &mut state, vec![]);
        assert!(at(&scrolled, "Task 2").is_none(), "the top scrolled away");
        assert!(at(&scrolled, "Task 35").is_some(), "the list scrolled down");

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
