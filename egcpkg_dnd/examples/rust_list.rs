//! egcpkg_dnd from Rust alone: two lists whose items can be sorted and moved between them,
//! and a trash that takes an item away. Runs without the `ecml` feature.
#[path = "shared/cjk_font.rs"]
mod cjk_font;
use egcpkg_dnd::{draggable, droppable, sortable};
use egui::{Id, Ui};
use egui_component::theme::{Theme, UiTheme};

struct State {
    /// Two lists of item names.
    lists: [Vec<String>; 2],
    trashed: Vec<String>,
}
impl Default for State {
    fn default() -> Self {
        let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
        Self {
            lists: [names(&["Apple", "Banana", "Cherry"]), names(&["Date"])],
            trashed: vec![],
        }
    }
}
impl State {
    /// Takes `name` out of whichever list holds it.
    fn take(&mut self, name: &str) -> Option<String> {
        self.lists.iter_mut().find_map(|list| {
            let at = list.iter().position(|n| n == name)?;
            Some(list.remove(at))
        })
    }
}

/// Draws the lists and the trash, and applies a drop.
fn show(ui: &mut Ui, theme: &Theme, state: &mut State) {
    let group = "fruit";
    let mut moved = None;
    ui.horizontal_top(|ui| {
        for (index, list) in state.lists.iter().enumerate() {
            ui.vertical(|ui| {
                ui.set_width(160.0);
                let r = sortable::render::<String, _>(
                    ui,
                    Id::unique(("list", index)),
                    // Framed, and outlined while an item can be dropped on it.
                    sortable::Style::new(theme),
                    sortable::Options::default().group(group),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        ui.set_min_height(120.0);
                        for name in list {
                            // The whole card starts a drag: no handle needed.
                            draggable::render(
                                ui,
                                Id::unique(("item", name)),
                                name.clone(),
                                draggable::Style::new(theme),
                                draggable::Options::default().group(group),
                                |ui| {
                                    item_frame(theme).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(name);
                                    })
                                },
                            );
                        }
                    },
                );
                if let Some(m) = r.moved {
                    moved = Some((index, m));
                }
            });
        }
    });
    let trash = droppable::render::<String, _>(
        ui,
        droppable::Style::new(theme),
        droppable::Options::default().group(group),
        |ui| ui.label(format!("Trash ({})", state.trashed.len())),
    );
    if let Some((to, m)) = moved {
        match m.from {
            // Within one list, move_within does the remove and insert.
            Some(from) => sortable::move_within(&mut state.lists[to], from, m.index),
            None => {
                if let Some(item) = state.take(&m.payload) {
                    let list = &mut state.lists[to];
                    list.insert(m.index.min(list.len()), item);
                }
            }
        }
    }
    if let Some(name) = trash.dropped
        && let Some(item) = state.take(&name)
    {
        state.trashed.push(item);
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
        "egcpkg_dnd from Rust",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 300.0]),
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
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(420.0, 300.0),
                )),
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
                // The strong outline of an area something is dragged over.
                egui::Shape::Rect(rect) if rect.stroke.width == 2.0 => {
                    out.push((HOVERED.to_owned(), rect.rect))
                }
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
    /// Stands for the outline of the area under a dragged item, among the texts.
    const HOVERED: &str = "<hovered outline>";

    fn at(texts: &[(String, egui::Rect)], text: &str) -> Pos2 {
        texts
            .iter()
            .find(|(t, _)| t == text)
            .unwrap_or_else(|| panic!("'{text}' is drawn"))
            .1
            .center()
    }
    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }
    }
    fn drag(ctx: &egui::Context, state: &mut State, from: Pos2, to: Pos2) {
        frame(
            ctx,
            state,
            vec![Event::PointerMoved(from), button(from, true)],
        );
        for step in 1..=10 {
            let pos = from + (to - from) * (step as f32 / 10.0);
            frame(ctx, state, vec![Event::PointerMoved(pos)]);
        }
        frame(ctx, state, vec![button(to, false)]);
        frame(ctx, state, vec![]);
    }

    /// Presses at `from` and moves to `to` without letting go, then waits for the
    /// gaps to settle. Returns where the texts are drawn.
    fn hold(
        ctx: &egui::Context,
        state: &mut State,
        from: Pos2,
        to: Pos2,
    ) -> Vec<(String, egui::Rect)> {
        frame(
            ctx,
            state,
            vec![Event::PointerMoved(from), button(from, true)],
        );
        for step in 1..=10 {
            let pos = from + (to - from) * (step as f32 / 10.0);
            frame(ctx, state, vec![Event::PointerMoved(pos)]);
        }
        for _ in 0..30 {
            frame(ctx, state, vec![]);
        }
        frame(ctx, state, vec![])
    }

    #[test]
    fn a_dragged_item_closes_its_place_and_opens_a_gap_where_it_would_land() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let rest = frame(&ctx, &mut state, vec![]);
        let step = at(&rest, "Banana").y - at(&rest, "Apple").y;

        // Over the other list, above Date: its own list closes up, Date moves down.
        let held = hold(
            &ctx,
            &mut state,
            at(&rest, "Apple"),
            at(&rest, "Date") - egui::vec2(0.0, 4.0),
        );
        let y = |texts: &[(String, egui::Rect)], name| at(texts, name).y;
        assert_eq!(y(&held, "Banana"), y(&rest, "Apple"));
        assert_eq!(y(&held, "Cherry"), y(&rest, "Banana"));
        assert_eq!(y(&held, "Date"), y(&rest, "Date") + step);

        // Away from every list: the gap goes back to where the item came from.
        let away = Pos2::new(410.0, 290.0);
        for _ in 0..30 {
            frame(&ctx, &mut state, vec![Event::PointerMoved(away)]);
        }
        let back = frame(&ctx, &mut state, vec![]);
        for name in ["Banana", "Cherry", "Date"] {
            assert_eq!(at(&back, name), at(&rest, name), "{name} is back in place");
        }
        frame(&ctx, &mut state, vec![button(away, false)]);
    }

    #[test]
    fn a_gap_inside_the_list_slides_the_items_after_it() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let rest = frame(&ctx, &mut state, vec![]);
        // Cherry, between Apple and Banana.
        let held = hold(
            &ctx,
            &mut state,
            at(&rest, "Cherry"),
            at(&rest, "Banana") - egui::vec2(0.0, 4.0),
        );
        let y = |texts: &[(String, egui::Rect)], name| at(texts, name).y;
        assert_eq!(y(&held, "Apple"), y(&rest, "Apple"));
        assert_eq!(y(&held, "Banana"), y(&rest, "Cherry"));
        let to = at(&rest, "Banana") - egui::vec2(0.0, 4.0);
        frame(&ctx, &mut state, vec![button(to, false)]);
        let landing = frame(&ctx, &mut state, vec![]);
        assert_eq!(state.lists[0], ["Apple", "Cherry", "Banana"]);
        // Cherry glides from where it was let go into its place.
        let landed = (0..30)
            .map(|_| frame(&ctx, &mut state, vec![]))
            .last()
            .unwrap();
        assert_ne!(at(&landing, "Cherry"), at(&landed, "Cherry"));
        assert_eq!(y(&landed, "Cherry"), y(&rest, "Banana"));
    }

    #[test]
    fn an_emptied_list_still_takes_items_and_is_outlined_under_one() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let rest = frame(&ctx, &mut state, vec![]);
        let first_list = at(&rest, "Apple");
        // Empty the first list into the second.
        for name in ["Apple", "Banana", "Cherry"] {
            let texts = frame(&ctx, &mut state, vec![]);
            drag(&ctx, &mut state, at(&texts, name), at(&texts, "Date"));
        }
        assert!(state.lists[0].is_empty());
        let texts = frame(&ctx, &mut state, vec![]);
        assert!(texts.iter().all(|(t, _)| t != HOVERED));

        // Held over the empty list, it is outlined.
        let held = hold(&ctx, &mut state, at(&texts, "Date"), first_list);
        let outline = held
            .iter()
            .find(|(t, _)| t == HOVERED)
            .expect("the list under the item is outlined")
            .1;
        assert!(outline.contains(first_list));
        frame(&ctx, &mut state, vec![button(first_list, false)]);
        frame(&ctx, &mut state, vec![]);
        assert_eq!(state.lists[0], ["Date"]);
    }

    #[test]
    fn items_sort_within_a_list_move_between_lists_and_go_to_the_trash() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let texts = frame(&ctx, &mut state, vec![]);
        // Below Cherry's centre: last.
        drag(
            &ctx,
            &mut state,
            at(&texts, "Apple"),
            at(&texts, "Cherry") + egui::vec2(0.0, 4.0),
        );
        assert_eq!(state.lists[0], ["Banana", "Cherry", "Apple"]);

        let texts = frame(&ctx, &mut state, vec![]);
        // Above Date's centre: first in the other list.
        drag(
            &ctx,
            &mut state,
            at(&texts, "Cherry"),
            at(&texts, "Date") - egui::vec2(0.0, 4.0),
        );
        assert_eq!(
            state.lists,
            [vec!["Banana", "Apple"], vec!["Cherry", "Date"]]
        );

        let texts = frame(&ctx, &mut state, vec![]);
        drag(
            &ctx,
            &mut state,
            at(&texts, "Banana"),
            at(&texts, "Trash (0)"),
        );
        assert_eq!(state.lists[0], ["Apple"]);
        assert_eq!(state.trashed, ["Banana"]);
    }

    #[test]
    fn a_drop_outside_every_area_changes_nothing() {
        let ctx = egui::Context::default();
        let mut state = State::default();
        let texts = frame(&ctx, &mut state, vec![]);
        drag(
            &ctx,
            &mut state,
            at(&texts, "Apple"),
            Pos2::new(410.0, 290.0),
        );
        assert_eq!(state.lists[0], ["Apple", "Banana", "Cherry"]);
        assert!(state.trashed.is_empty());
    }
}
