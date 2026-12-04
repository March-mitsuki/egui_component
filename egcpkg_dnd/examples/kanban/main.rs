//! A kanban board built from the egcpkg_dnd package: the application owns the columns and
//! cards and moves a card when a column's drop zone reports a drop.
use egui_component::{ecml, theme::UiTheme};

struct Card {
    id: u32,
    title: String,
}
struct Column {
    id: u32,
    title: String,
    cards: Vec<Card>,
}
#[derive(Default)]
struct State {
    columns: Vec<Column>,
    /// The payload of the last drop: the dragged card's id.
    dropped: String,
}
impl State {
    /// Moves the card named by `dropped` to the end of column `to`.
    fn drop_on(&mut self, to: u32) {
        let Ok(card) = self.dropped.parse::<u32>() else {
            return;
        };
        let Some(card) = self.columns.iter_mut().find_map(|column| {
            let at = column.cards.iter().position(|c| c.id == card)?;
            Some(column.cards.remove(at))
        }) else {
            return;
        };
        if let Some(column) = self.columns.iter_mut().find(|c| c.id == to) {
            column.cards.push(card);
        }
    }
}

fn builder() -> ecml::Builder<State> {
    ecml::View::<State>::builder()
        .package(egcpkg_dnd::package())
        .model("dropped", |s| s.dropped.clone(), |s, v| s.dropped = v)
        .list(
            "columns",
            |s| Box::new(s.columns.iter()),
            |s, id| s.columns.iter_mut().find(|c| c.id == *id),
            |c| c.id,
            |column| {
                column
                    .bind("title", |_, c| c.title.clone())
                    .bind("count", |_, c| c.cards.len() as i32)
                    .bind("empty", |_, c| c.cards.is_empty())
                    .on("drop", |s, id: &u32| s.drop_on(*id))
                    .list(
                        "cards",
                        |_, c| Box::new(c.cards.iter()),
                        |c, id| c.cards.iter_mut().find(|card| card.id == *id),
                        |card| card.id,
                        |card| {
                            card.bind("title", |_, c| c.title.clone())
                                .bind("payload", |_, c| c.id.to_string())
                        },
                    )
            },
        )
}

fn initial_state() -> State {
    let mut next = 0;
    let mut column = |id, title: &str, cards: &[&str]| Column {
        id,
        title: title.into(),
        cards: cards
            .iter()
            .map(|title| {
                next += 1;
                Card {
                    id: next,
                    title: (*title).into(),
                }
            })
            .collect(),
    };
    State {
        columns: vec![
            column(
                1,
                "To do",
                &["Write the docs", "Add tests", "Design the logo"],
            ),
            column(2, "Doing", &["Drag and drop"]),
            column(3, "Done", &[]),
        ],
        dropped: String::new(),
    }
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("../../../examples/theme.json")).unwrap()
}

struct App {
    state: State,
    view: ecml::View<State>,
    ui_theme: UiTheme,
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let theme = &self.ui_theme.dark;
        egui::CentralPanel::default().show(ui, |ui| {
            self.view.show(ui, theme, &mut self.state);
        });
    }
}

fn main() -> eframe::Result {
    let view = builder()
        .load(ecml::source!("examples/kanban/board.ecml"))
        .expect("initial ECML template must be valid");
    let app = App {
        state: initial_state(),
        view,
        ui_theme: theme(),
    };
    eframe::run_native(
        "egcpkg_dnd kanban — edit examples/kanban/board.ecml or ecml/*.ecml",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([700.0, 420.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput};

    /// Runs a frame and returns where each text was drawn.
    fn frame(
        ctx: &egui::Context,
        view: &mut ecml::View<State>,
        state: &mut State,
        events: Vec<Event>,
    ) -> Vec<(String, egui::Rect)> {
        let theme = theme();
        let output = ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(700.0, 420.0),
                )),
                ..Default::default()
            },
            |ui| view.show(ui, &theme.dark, state),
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
            collect(&clipped.shape, &mut texts);
        }
        output.drop_without_applying_deltas();
        texts
    }
    fn at(texts: &[(String, egui::Rect)], text: &str) -> Pos2 {
        texts
            .iter()
            .find(|(t, _)| t == text)
            .unwrap_or_else(|| panic!("'{text}' is drawn"))
            .1
            .center()
    }
    /// Presses at `from`, moves to `to` in steps, and releases there.
    fn drag(
        ctx: &egui::Context,
        view: &mut ecml::View<State>,
        state: &mut State,
        from: Pos2,
        to: Pos2,
    ) {
        frame(
            ctx,
            view,
            state,
            vec![Event::PointerMoved(from), button(from, true)],
        );
        for step in 1..=10 {
            let pos = from + (to - from) * (step as f32 / 10.0);
            frame(ctx, view, state, vec![Event::PointerMoved(pos)]);
        }
        frame(ctx, view, state, vec![button(to, false)]);
        frame(ctx, view, state, vec![]);
    }
    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }
    fn titles(state: &State) -> Vec<Vec<&str>> {
        state
            .columns
            .iter()
            .map(|c| c.cards.iter().map(|card| card.title.as_str()).collect())
            .collect()
    }

    #[test]
    fn dragging_a_card_onto_another_column_moves_it() {
        let ctx = egui::Context::default();
        let mut view = builder()
            .load(ecml::source!("examples/kanban/board.ecml"))
            .unwrap();
        let mut state = initial_state();
        let texts = frame(&ctx, &mut view, &mut state, vec![]);
        assert!(view.last_error().is_none(), "{:?}", view.last_error());
        let from = at(&texts, "Write the docs");
        let to = at(&texts, "Drop cards here");
        drag(&ctx, &mut view, &mut state, from, to);
        assert_eq!(
            titles(&state),
            [
                vec!["Add tests", "Design the logo"],
                vec!["Drag and drop"],
                vec!["Write the docs"],
            ]
        );
        assert_eq!(state.dropped, "1");
    }

    #[test]
    fn a_release_outside_every_zone_changes_nothing() {
        let ctx = egui::Context::default();
        let mut view = builder()
            .load(ecml::source!("examples/kanban/board.ecml"))
            .unwrap();
        let mut state = initial_state();
        let texts = frame(&ctx, &mut view, &mut state, vec![]);
        let from = at(&texts, "Write the docs");
        drag(&ctx, &mut view, &mut state, from, Pos2::new(650.0, 400.0));
        assert_eq!(titles(&state)[0].len(), 3);
        assert!(state.dropped.is_empty());
    }
}
