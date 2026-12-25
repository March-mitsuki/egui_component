//! A grid of 4 columns, 100 by 50 points a cell and no gap, driven by the pointer.
use egcpkg_grid_layout::{
    Change, Compact, Edge, GridItem, GridLayout, GridLayoutResponse, Layout, Placement, handle,
};
use egui::{Event, Id, Key, PointerButton, Pos2, RawInput, Rect, Sense, Ui, Vec2, pos2, vec2};
use egui_component::theme::UiTheme;
use std::collections::BTreeMap;

struct Test {
    ctx: egui::Context,
    layout: Layout,
    columns: u32,
    compact: Compact,
    enabled: bool,
    /// The items drawn, in this order.
    items: Vec<&'static str>,
    configure: fn(GridItem) -> GridItem,
    content: fn(&mut Ui),
}
struct Seen {
    grid: GridLayoutResponse<()>,
    /// Where each item's cells are.
    rects: BTreeMap<&'static str, Rect>,
}
impl Test {
    /// `a` over `b` in the left half, `c` in the right one.
    fn new() -> Self {
        let ctx = egui::Context::default();
        let theme = UiTheme::from_json_bytes(include_bytes!("../examples/theme.json")).unwrap();
        egui_component::set_theme(&ctx, theme);
        Self {
            ctx,
            layout: Layout::new()
                .with("a", Placement::new(0, 0, 2, 2))
                .with("b", Placement::new(0, 2, 2, 2))
                .with("c", Placement::new(2, 0, 2, 2)),
            columns: 4,
            compact: Compact::Vertical,
            enabled: true,
            items: vec!["a", "b", "c"],
            configure: |item| item,
            content: |_| {},
        }
    }
    fn frame(&mut self, events: Vec<Event>) -> Seen {
        let mut seen = None;
        let input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 600.0))),
            ..Default::default()
        };
        let ctx = self.ctx.clone();
        ctx.run_ui(input, |ui| {
            let mut rects = BTreeMap::new();
            let mut changed = seen.as_ref().is_some_and(|s: &Seen| s.grid.changed);
            let mut grid = ui
                .add_enabled_ui(self.enabled, |ui| {
                    GridLayout::new(Id::unique("grid"), &mut self.layout)
                        .columns(self.columns)
                        .row_height(50.0)
                        .gap(Vec2::ZERO)
                        .compact(self.compact)
                        .show(ui, |ui| {
                            for key in &self.items {
                                let r = (self.configure)(GridItem::new(*key).default_size(2, 1))
                                    .show(ui, self.content);
                                rects.insert(*key, r.response.rect);
                            }
                        })
                })
                .inner;
            changed |= grid.changed;
            grid.changed = changed;
            seen = Some(Seen { grid, rects });
        })
        .drop_without_applying_deltas();
        seen.unwrap()
    }
    /// Waits for what slides to arrive.
    fn settle(&mut self) -> Seen {
        for _ in 0..90 {
            self.frame(vec![]);
        }
        self.frame(vec![])
    }
    /// Presses at `from` and holds at `to`.
    fn hold(&mut self, from: Pos2, to: Pos2) -> Seen {
        self.settle();
        self.frame(vec![Event::PointerMoved(from), button(from, true)]);
        for step in 1..=5 {
            let pos = from + (to - from) * (step as f32 / 5.0);
            self.frame(vec![Event::PointerMoved(pos)]);
        }
        self.settle()
    }
    fn at(&self, key: &str) -> [u32; 4] {
        let p = self.layout.get(key).unwrap();
        [p.x, p.y, p.w, p.h]
    }
}
fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}
fn escape() -> Event {
    Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}
fn cells([x, y, w, h]: [u32; 4]) -> Rect {
    let scale = |a: u32, b: u32| vec2(a as f32 * 100.0, b as f32 * 50.0);
    Rect::from_min_size(scale(x, y).to_pos2(), scale(w, h))
}

#[test]
fn items_are_drawn_in_their_cells() {
    let mut t = Test::new();
    let seen = t.frame(vec![]);
    assert_eq!(seen.rects["a"], cells([0, 0, 2, 2]));
    assert_eq!(seen.rects["b"], cells([0, 2, 2, 2]));
    assert_eq!(seen.rects["c"], cells([2, 0, 2, 2]));
    assert_eq!(seen.grid.response.rect, cells([0, 0, 4, 4]));
    assert!(!seen.grid.changed && seen.grid.active.is_none());
}

#[test]
fn a_moved_item_shows_its_place_and_is_written_when_let_go() {
    let mut t = Test::new();
    let before = t.layout.clone();
    // `a` to the right half, held by a point that is not its corner.
    let (from, to) = (pos2(50.0, 30.0), pos2(260.0, 35.0));
    let held = t.hold(from, to);
    let active = held.grid.active.unwrap();
    assert_eq!((active.key.as_str(), active.change), ("a", Change::Move));
    assert_eq!(active.placement, Some(Placement::new(2, 0, 2, 2)));
    assert_eq!(held.rects["c"], cells([2, 2, 2, 2]), "c makes room");
    assert_eq!(held.rects["b"], cells([0, 0, 2, 2]), "b rises");
    assert_eq!(t.layout, before, "not written while held");

    assert!(t.frame(vec![button(to, false)]).grid.changed);
    assert_eq!(t.at("a"), [2, 0, 2, 2]);
    assert_eq!(t.at("b"), [0, 0, 2, 2]);
    assert_eq!(t.at("c"), [2, 2, 2, 2]);
    let after = t.frame(vec![]).grid;
    assert!(!after.changed && after.active.is_none());
}

#[test]
fn escape_or_letting_go_outside_leaves_the_layout_alone() {
    let mut t = Test::new();
    let before = t.layout.clone();
    let (from, to) = (pos2(50.0, 30.0), pos2(260.0, 35.0));
    t.hold(from, to);
    assert!(t.frame(vec![escape()]).grid.active.is_none());
    assert!(!t.frame(vec![button(to, false)]).grid.changed);
    assert_eq!(t.layout, before);

    let outside = pos2(-60.0, 30.0);
    let held = t.hold(from, outside);
    assert_eq!(held.grid.active.unwrap().placement, None);
    assert_eq!(held.rects["b"], cells([0, 2, 2, 2]), "all are in place");
    assert!(!t.frame(vec![button(outside, false)]).grid.changed);
    assert_eq!(t.layout, before);
}

#[test]
fn free_items_stay_where_they_are_put() {
    let mut t = Test::new();
    t.compact = Compact::None;
    let (from, to) = (pos2(50.0, 30.0), pos2(50.0, 330.0));
    t.hold(from, to);
    assert!(t.frame(vec![button(to, false)]).grid.changed);
    assert_eq!(t.at("a"), [0, 6, 2, 2]);
    assert_eq!(t.at("b"), [0, 2, 2, 2]);
}

#[test]
fn a_corner_resizes_within_the_limits() {
    let mut t = Test::new();
    t.configure = |item| item.min_size(1, 2).max_size(3, 9);
    let corner = pos2(197.0, 97.0);
    // Follows the pointer; its cells are the nearest ones.
    let held = t.hold(corner, corner + vec2(60.0, 70.0));
    assert_eq!(held.rects["a"].size(), vec2(260.0, 170.0));
    let active = held.grid.active.unwrap();
    assert_eq!(active.change, Change::Resize);
    assert_eq!(active.placement, Some(Placement::new(0, 0, 3, 3)));
    assert_eq!(held.rects["b"], cells([0, 3, 2, 2]), "b is pushed down");
    assert_eq!(held.rects["c"], cells([2, 3, 2, 2]), "and so is c");
    let to = corner + vec2(60.0, 70.0);
    assert!(t.frame(vec![button(to, false)]).grid.changed);
    assert_eq!(t.at("a"), [0, 0, 3, 3]);

    let corner = pos2(297.0, 147.0);
    for (to, size) in [(pos2(390.0, 147.0), [3, 3]), (pos2(5.0, 5.0), [1, 2])] {
        t.hold(corner, to);
        t.frame(vec![button(to, false)]);
        let [_, _, w, h] = t.at("a");
        assert_eq!([w, h], size);
    }
}

#[test]
fn escape_ends_a_resize() {
    let mut t = Test::new();
    let before = t.layout.clone();
    let corner = pos2(197.0, 97.0);
    t.hold(corner, corner + vec2(100.0, 50.0));
    assert!(t.frame(vec![escape()]).grid.active.is_none());
    let to = corner + vec2(100.0, 50.0);
    assert!(!t.frame(vec![button(to, false)]).grid.changed);
    assert_eq!(t.layout, before);
}

#[test]
fn a_left_edge_moves_with_the_right_one_in_place() {
    let mut t = Test::new();
    t.configure = |item| item.resize_edges([Edge::Left]);
    let edge = pos2(203.0, 50.0);
    let to = edge + vec2(100.0, 0.0);
    t.hold(edge, to);
    t.frame(vec![button(to, false)]);
    assert_eq!(t.at("c"), [3, 0, 1, 2]);
}

#[test]
fn fewer_columns_change_nothing_until_the_user_does() {
    let mut t = Test::new();
    let before = t.layout.clone();
    t.columns = 2;
    let seen = t.settle();
    assert_eq!(seen.rects["c"].size(), vec2(400.0, 100.0));
    assert_eq!(seen.grid.response.rect.height(), 300.0, "stacked");
    assert_eq!(t.layout, before);
    t.columns = 4;
    assert_eq!(t.settle().rects["c"], cells([2, 0, 2, 2]));
}

#[test]
fn fewer_columns_during_a_resize_do_no_harm() {
    let mut t = Test::new();
    let corner = pos2(397.0, 97.0);
    t.hold(corner, corner + vec2(0.0, 50.0));
    t.columns = 1;
    t.settle();
}

#[test]
fn a_new_item_is_placed_and_written_and_a_hidden_one_keeps_its_place() {
    let mut t = Test::new();
    t.settle();
    t.items.push("new");
    assert!(t.frame(vec![]).grid.changed);
    assert_eq!(t.at("new"), [2, 2, 2, 1]);
    assert!(!t.frame(vec![]).grid.changed, "told once");

    // Without `a`, `b` rises; `a` comes back to its own place.
    t.items.retain(|key| *key != "a");
    assert_eq!(t.settle().rects["b"], cells([0, 0, 2, 2]));
    assert_eq!(t.at("a"), [0, 0, 2, 2]);
    t.items.push("a");
    assert_eq!(t.frame(vec![]).rects["a"], cells([0, 0, 2, 2]));
    assert_eq!(t.settle().rects["b"], cells([0, 2, 2, 2]));
}

#[test]
fn what_is_fixed_or_disabled_does_not_move() {
    let (from, to) = (pos2(50.0, 30.0), pos2(260.0, 35.0));
    let corner = pos2(197.0, 97.0);
    for fixed in [true, false] {
        let mut t = Test::new();
        let before = t.layout.clone();
        if fixed {
            t.configure = |item| item.movable(false).resizable(false);
        } else {
            t.enabled = false;
        }
        for from in [from, corner] {
            assert!(t.hold(from, to).grid.active.is_none());
            t.frame(vec![button(to, false)]);
        }
        assert_eq!(t.layout, before);
    }
}

#[test]
fn with_a_handle_only_the_handle_starts_a_drag() {
    let mut t = Test::new();
    t.content = |ui| {
        handle(ui, |ui| {
            ui.allocate_exact_size(vec2(200.0, 20.0), Sense::hover())
        });
    };
    let to = pos2(260.0, 10.0);
    assert!(t.hold(pos2(50.0, 60.0), to).grid.active.is_none());
    t.frame(vec![button(to, false)]);
    assert!(t.hold(pos2(50.0, 10.0), to).grid.active.is_some());
    t.frame(vec![button(to, false)]);
    assert_eq!(t.at("a"), [2, 0, 2, 2]);
}

#[test]
fn the_content_keeps_its_ids_while_it_is_dragged() {
    let mut t = Test::new();
    t.items = vec!["a"];
    t.content = |ui| {
        let id = ui.scope_id();
        ui.data_mut(|d| d.insert_temp(Id::unique("content id"), id));
    };
    let content = |t: &Test| t.ctx.data(|d| d.get_temp::<Id>(Id::unique("content id")));
    t.settle();
    let rest = content(&t);
    assert!(rest.is_some());
    t.hold(pos2(50.0, 30.0), pos2(150.0, 60.0));
    assert_eq!(content(&t), rest);
}

#[test]
fn a_resized_item_slides_into_its_cells_from_where_it_was_let_go() {
    let mut t = Test::new();
    let corner = pos2(197.0, 97.0);
    let to = corner + vec2(60.0, 0.0);
    assert_eq!(t.hold(corner, to).rects["a"].width(), 260.0);
    t.frame(vec![button(to, false)]);
    let width = t.frame(vec![]).rects["a"].width();
    assert!(width > 260.0 && width < 300.0, "{width}");
    assert_eq!(t.settle().rects["a"], cells([0, 0, 3, 2]));
}
