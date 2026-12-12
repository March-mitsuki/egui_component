//! A kanban board built from the egcpkg_dnd package: the application owns the columns and
//! cards, and moves them when a Sortable or Droppable reports a drop.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
use egcpkg_dnd::sortable::move_within;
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
    archived: Vec<String>,
    /// The payload of the last drop: the dragged card's or column's id.
    dropped: String,
    /// Where a Sortable placed it, counted without it.
    index: i32,
}
impl State {
    /// Takes the card named by `dropped` out of its column.
    fn take_dropped_card(&mut self) -> Option<Card> {
        let card = self.dropped.parse::<u32>().ok()?;
        self.columns.iter_mut().find_map(|column| {
            let at = column.cards.iter().position(|c| c.id == card)?;
            Some(column.cards.remove(at))
        })
    }
    /// Moves the dropped card into column `to`, at `index`.
    fn move_card(&mut self, to: u32) {
        let Some(card) = self.take_dropped_card() else {
            return;
        };
        if let Some(column) = self.columns.iter_mut().find(|c| c.id == to) {
            let at = usize::try_from(self.index)
                .unwrap_or(0)
                .min(column.cards.len());
            column.cards.insert(at, card);
        }
    }
    /// Moves the dropped column to `index`.
    fn move_column(&mut self) {
        let Ok(id) = self.dropped.parse::<u32>() else {
            return;
        };
        if let Some(from) = self.columns.iter().position(|c| c.id == id) {
            move_within(
                &mut self.columns,
                from,
                usize::try_from(self.index).unwrap_or(0),
            );
        }
    }
    fn archive(&mut self) {
        if let Some(card) = self.take_dropped_card() {
            self.archived.push(card.title);
        }
    }
}

fn builder() -> ecml::Builder<State> {
    ecml::View::<State>::builder()
        .package(egcpkg_dnd::package())
        .model("dropped", |s| s.dropped.clone(), |s, v| s.dropped = v)
        .model("index", |s| s.index, |s, v| s.index = v)
        .bind("archived", |s| s.archived.len() as i32)
        .bind("grip", |_| egui_component::icon::lucide::GRIP_VERTICAL)
        .on("move_column", State::move_column)
        .on("archive", State::archive)
        .list(
            "columns",
            |s| Box::new(s.columns.iter()),
            |s, id| s.columns.iter_mut().find(|c| c.id == *id),
            |c| c.id,
            |column| {
                column
                    .bind("title", |_, c| c.title.clone())
                    .bind("payload", |_, c| c.id.to_string())
                    .bind("count", |_, c| c.cards.len() as i32)
                    .bind("empty", |_, c| c.cards.is_empty())
                    .on("move_card", |s, id: &u32| s.move_card(*id))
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
        ..Default::default()
    }
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap()
}

/// The theme matching egui's light or dark mode, which follows the system; the panel
/// takes the theme's background so the two never disagree.
fn pick<'t>(ui_theme: &'t UiTheme, ctx: &egui::Context) -> &'t egui_component::theme::Theme {
    let theme = if ctx.global_style().visuals.dark_mode {
        &ui_theme.dark
    } else {
        &ui_theme.light
    };
    ctx.global_style_mut(|style| style.visuals.panel_fill = theme.colors.bg.base);
    theme
}

struct App {
    state: State,
    view: ecml::View<State>,
    ui_theme: UiTheme,
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        cjk_font::apply(ui.ctx());
        let theme = pick(&self.ui_theme, ui.ctx());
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
            viewport: egui::ViewportBuilder::default().with_inner_size([700.0, 480.0]),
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
        cjk_font::apply(ctx);
        let output = ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(700.0, 480.0),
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
    /// The grip just left of `text`, which starts the drag of its card or column.
    fn grip(texts: &[(String, egui::Rect)], text: &str) -> Pos2 {
        let rect = texts
            .iter()
            .find(|(t, _)| t == text)
            .unwrap_or_else(|| panic!("'{text}' is drawn"))
            .1;
        rect.left_center() - egui::vec2(12.0, 0.0)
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

    fn load() -> (
        egui::Context,
        ecml::View<State>,
        State,
        Vec<(String, egui::Rect)>,
    ) {
        let ctx = egui::Context::default();
        let mut view = builder()
            .load(ecml::source!("examples/kanban/board.ecml"))
            .unwrap();
        let mut state = initial_state();
        let texts = frame(&ctx, &mut view, &mut state, vec![]);
        assert!(view.last_error().is_none(), "{:?}", view.last_error());
        (ctx, view, state, texts)
    }

    #[test]
    fn a_card_moves_onto_an_empty_column() {
        let (ctx, mut view, mut state, texts) = load();
        // The card's text is not a handle: it starts no drag.
        let to = at(&texts, "Drop cards here");
        drag(
            &ctx,
            &mut view,
            &mut state,
            at(&texts, "Write the docs"),
            to,
        );
        assert_eq!(titles(&state)[2].len(), 0);
        let from = grip(&texts, "Write the docs");
        // Anywhere in the column takes it, far from its only text.
        let hint = texts
            .iter()
            .find(|(t, _)| t == "Drop cards here")
            .unwrap()
            .1;
        let to = hint.right_bottom() + egui::vec2(40.0, 100.0);
        drag(&ctx, &mut view, &mut state, from, to);
        assert_eq!(
            titles(&state),
            [
                vec!["Add tests", "Design the logo"],
                vec!["Drag and drop"],
                vec!["Write the docs"],
            ]
        );
        assert_eq!((state.dropped.as_str(), state.index), ("1", 0));
    }

    #[test]
    fn a_card_is_sorted_within_its_column_and_into_another() {
        let (ctx, mut view, mut state, texts) = load();
        // Just above the first card's centre: before it.
        let from = grip(&texts, "Design the logo");
        let to = at(&texts, "Write the docs") - egui::vec2(0.0, 4.0);
        drag(&ctx, &mut view, &mut state, from, to);
        assert_eq!(
            titles(&state)[0],
            ["Design the logo", "Write the docs", "Add tests"]
        );
        // Just below the other column's card: after it.
        let texts = frame(&ctx, &mut view, &mut state, vec![]);
        let from = grip(&texts, "Add tests");
        let to = at(&texts, "Drag and drop") + egui::vec2(0.0, 4.0);
        drag(&ctx, &mut view, &mut state, from, to);
        assert_eq!(titles(&state)[1], ["Drag and drop", "Add tests"]);
    }

    #[test]
    fn a_column_dragged_by_its_grip_reorders_the_columns() {
        let (ctx, mut view, mut state, texts) = load();
        let grip = |text| grip(&texts, text);
        // The title itself is not a handle: it starts no drag.
        drag(
            &ctx,
            &mut view,
            &mut state,
            at(&texts, "Done (0)"),
            grip("To do (3)"),
        );
        let order: Vec<&str> = state.columns.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(order, ["To do", "Doing", "Done"]);
        // The first column's grip is left of its centre: before it.
        drag(
            &ctx,
            &mut view,
            &mut state,
            grip("Done (0)"),
            grip("To do (3)"),
        );
        let order: Vec<&str> = state.columns.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(order, ["Done", "To do", "Doing"]);
        assert_eq!(
            titles(&state)[1].len(),
            3,
            "the cards moved with their column"
        );
    }

    #[test]
    fn a_card_dropped_on_the_archive_leaves_the_board() {
        let (ctx, mut view, mut state, texts) = load();
        let from = grip(&texts, "Drag and drop");
        let to = at(&texts, "Drop a card here to archive it (0 archived)");
        drag(&ctx, &mut view, &mut state, from, to);
        assert_eq!(state.archived, ["Drag and drop"]);
        assert!(titles(&state)[1].is_empty());
    }

    #[test]
    fn a_held_card_closes_its_column_and_opens_a_gap_in_the_other() {
        let (ctx, mut view, mut state, rest) = load();
        let y = |texts: &[(String, egui::Rect)], text| at(texts, text).y;
        let step = y(&rest, "Add tests") - y(&rest, "Write the docs");
        let from = grip(&rest, "Write the docs");
        let to = at(&rest, "Drag and drop") - egui::vec2(0.0, 4.0);
        frame(
            &ctx,
            &mut view,
            &mut state,
            vec![Event::PointerMoved(from), button(from, true)],
        );
        for step in 1..=10 {
            let pos = from + (to - from) * (step as f32 / 10.0);
            frame(&ctx, &mut view, &mut state, vec![Event::PointerMoved(pos)]);
        }
        for _ in 0..30 {
            frame(&ctx, &mut view, &mut state, vec![]);
        }
        let held = frame(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(y(&held, "Add tests"), y(&rest, "Write the docs"));
        assert_eq!(y(&held, "Design the logo"), y(&rest, "Add tests"));
        assert_eq!(y(&held, "Drag and drop"), y(&rest, "Drag and drop") + step);
        frame(&ctx, &mut view, &mut state, vec![button(to, false)]);
        frame(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(titles(&state)[1], ["Write the docs", "Drag and drop"]);
    }

    #[test]
    fn a_release_outside_every_area_changes_nothing() {
        let (ctx, mut view, mut state, texts) = load();
        let from = grip(&texts, "Write the docs");
        drag(&ctx, &mut view, &mut state, from, Pos2::new(650.0, 460.0));
        assert_eq!(titles(&state)[0].len(), 3);
        assert!(state.dropped.is_empty());
    }
}
