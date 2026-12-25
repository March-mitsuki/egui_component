//! The drag layer, used as another crate does: through its public API alone.
use egcpkg_dnd::{
    drag::{self, DropTarget, Outcome, Phase},
    draggable::{Draggable, Place},
    droppable::Droppable,
    sortable::{Sortable, SortableItem},
};
use egui::{Event, Id, Key, PointerButton, Pos2, RawInput, Rect, Ui, pos2, vec2};
use egui_component::theme::UiTheme;

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    let theme = UiTheme::from_json_bytes(include_bytes!("../examples/theme.json")).unwrap();
    egui_component::set_theme(&ctx, theme);
    ctx
}
fn frame<T>(ctx: &egui::Context, events: Vec<Event>, mut draw: impl FnMut(&mut Ui) -> T) -> T {
    let mut out = None;
    let input = RawInput {
        events,
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
        ..Default::default()
    };
    ctx.run_ui(input, |ui| out = Some(draw(ui)))
        .drop_without_applying_deltas();
    out.unwrap()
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
fn square(x: f32, y: f32, side: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(side, side))
}

const ITEM: Rect = Rect {
    min: pos2(10.0, 10.0),
    max: pos2(50.0, 30.0),
};
const OUTER: Pos2 = pos2(110.0, 110.0);
const INNER: Pos2 = pos2(200.0, 200.0);
const NOWHERE: Pos2 = pos2(380.0, 20.0);

/// What one frame of [`scene`] saw.
#[derive(Debug, Default, PartialEq)]
struct Seen {
    phase: Option<Phase>,
    dragging: bool,
    stopped: Option<Outcome>,
    inner_over: bool,
    outer_over: bool,
    inner_dropped: Option<u32>,
    outer_dropped: Option<u32>,
}
/// An item, and a target inside another one.
fn scene(ui: &mut Ui) -> Seen {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(ITEM));
    let item = Draggable::new(Id::unique("item"), 7_u32).show(&mut child, |ui| {
        ui.allocate_exact_size(ITEM.size(), egui::Sense::hover());
    });
    let inner = DropTarget::new(Id::unique("inner")).show::<u32>(ui, square(150.0, 150.0, 100.0));
    let outer = DropTarget::new(Id::unique("outer")).show::<u32>(ui, square(100.0, 100.0, 200.0));
    Seen {
        phase: drag::current(ui.ctx()).map(|d| d.phase),
        dragging: item.dragging,
        stopped: item.stopped,
        inner_over: inner.over.is_some(),
        outer_over: outer.over.is_some(),
        inner_dropped: inner.dropped.map(|d| *d.payload),
        outer_dropped: outer.dropped.map(|d| *d.payload),
    }
}
/// Lifts the item and holds it at `to`.
fn hold(ctx: &egui::Context, to: Pos2) -> Seen {
    let from = ITEM.center();
    // Until it has landed from the drag before.
    for _ in 0..90 {
        frame(ctx, vec![], scene);
    }
    frame(
        ctx,
        vec![Event::PointerMoved(from), button(from, true)],
        scene,
    );
    frame(ctx, vec![Event::PointerMoved(to)], scene);
    frame(ctx, vec![], scene)
}

#[test]
fn only_the_innermost_target_gets_a_payload() {
    let ctx = context();
    let held = hold(&ctx, INNER);
    assert!(held.inner_over && !held.outer_over, "{held:?}");
    let dropped = frame(&ctx, vec![button(INNER, false)], scene);
    assert_eq!(dropped.phase, Some(Phase::Released));
    assert_eq!(
        (dropped.inner_dropped, dropped.outer_dropped),
        (Some(7), None)
    );
    let after = frame(&ctx, vec![], scene);
    assert_eq!(after.stopped, Some(Outcome::Dropped));
    assert_eq!(after.phase, None);
    assert_eq!(frame(&ctx, vec![], scene).stopped, None, "told once");

    let held = hold(&ctx, OUTER);
    assert!(held.outer_over && !held.inner_over, "{held:?}");
    let dropped = frame(&ctx, vec![button(OUTER, false)], scene);
    assert_eq!(
        (dropped.inner_dropped, dropped.outer_dropped),
        (None, Some(7))
    );
}

#[test]
fn a_release_over_no_target_is_missed() {
    let ctx = context();
    hold(&ctx, NOWHERE);
    frame(&ctx, vec![button(NOWHERE, false)], scene);
    assert_eq!(frame(&ctx, vec![], scene).stopped, Some(Outcome::Missed));
}

#[test]
fn escape_and_cancel_end_the_drag_without_a_drop() {
    for by_escape in [true, false] {
        let ctx = context();
        assert!(hold(&ctx, INNER).inner_over);
        let ended = if by_escape {
            frame(&ctx, vec![escape()], scene)
        } else {
            drag::cancel(&ctx);
            frame(&ctx, vec![], scene)
        };
        assert_eq!(ended.phase, Some(Phase::Cancelled));
        assert!(!ended.dragging && !ended.inner_over && ended.inner_dropped.is_none());
        // The button is still down: the drag does not start again, nor does letting go drop.
        let after = frame(&ctx, vec![], scene);
        assert_eq!(after.stopped, Some(Outcome::Cancelled));
        assert_eq!(after.phase, None);
        let released = frame(&ctx, vec![button(INNER, false)], scene);
        assert_eq!(released, Seen::default());
    }
}

#[test]
fn the_drag_tells_where_the_content_is_and_keeps_to_its_group_and_type() {
    let ctx = context();
    let grab = vec2(5.0, 6.0);
    let mut draw = |ui: &mut Ui| {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(ITEM));
        Draggable::new(Id::unique("item"), 7_u32)
            .group("a")
            .place(Place::Collapse)
            .show(&mut child, |ui| {
                ui.allocate_exact_size(ITEM.size(), egui::Sense::hover());
            });
        let all = ui.max_rect();
        let other_group = DropTarget::new(Id::unique("b"))
            .group("b")
            .show::<u32>(ui, all);
        let other_type = DropTarget::new(Id::unique("c"))
            .group("a")
            .show::<u8>(ui, all);
        assert!(!other_group.active && !other_type.active);
        let target = DropTarget::new(Id::unique("d"))
            .group("a")
            .show::<u32>(ui, all);
        (target.over.map(|o| o.rect), child.min_rect().size())
    };
    let from = ITEM.min + grab;
    frame(&ctx, vec![], &mut draw);
    frame(
        &ctx,
        vec![Event::PointerMoved(from), button(from, true)],
        &mut draw,
    );
    let to = pos2(200.0, 100.0);
    frame(&ctx, vec![Event::PointerMoved(to)], &mut draw);
    let (rect, place) = frame(&ctx, vec![], &mut draw);
    assert_eq!(rect, Some(Rect::from_min_size(to - grab, ITEM.size())));
    assert_eq!(place, egui::Vec2::ZERO, "a collapsed place takes no room");
}

#[test]
fn a_droppable_in_a_list_of_its_group_takes_the_item_for_itself() {
    let ctx = context();
    let mut draw = |ui: &mut Ui| {
        let list = Sortable::new(Id::unique("list")).show::<u32, _>(ui, |ui| {
            let item = SortableItem::new(Id::unique("item"), 7_u32).show(ui, |ui| ui.label("item"));
            // Keeps the gap open while the item is over the bin, so the bin stays put.
            SortableItem::new(Id::unique("next"), 8_u32).show(ui, |ui| ui.label("next"));
            let bin = Droppable::new().show::<u32, _>(ui, |ui| ui.label("bin"));
            let places = [item.response.rect.center(), bin.response.rect.center()];
            (places, bin.dropped.map(|d| *d.payload))
        });
        (list.inner.0, list.inner.1, list.moved.is_some())
    };
    let ([from, to], ..) = frame(&ctx, vec![], &mut draw);
    frame(
        &ctx,
        vec![Event::PointerMoved(from), button(from, true)],
        &mut draw,
    );
    for _ in 0..90 {
        frame(&ctx, vec![Event::PointerMoved(to)], &mut draw);
    }
    let (_, dropped, moved) = frame(&ctx, vec![button(to, false)], &mut draw);
    assert_eq!((dropped, moved), (Some(7), false));
}

#[test]
fn asking_between_frames_does_not_hide_the_release() {
    let ctx = context();
    hold(&ctx, INNER);
    assert_eq!(drag::current(&ctx).map(|d| d.phase), Some(Phase::Dragging));
    let dropped = frame(&ctx, vec![button(INNER, false)], scene);
    assert_eq!(dropped.inner_dropped, Some(7));
}

#[test]
fn an_item_can_be_caught_while_it_glides_back() {
    let ctx = context();
    hold(&ctx, NOWHERE);
    frame(&ctx, vec![button(NOWHERE, false)], scene);
    frame(&ctx, vec![], scene);
    let from = ITEM.center();
    frame(&ctx, vec![Event::PointerMoved(from)], scene);
    frame(&ctx, vec![button(from, true)], scene);
    assert!(frame(&ctx, vec![], scene).dragging);
}
