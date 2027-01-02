use super::*;
use crate::font::FontWeight;
use crate::theme::{Theme, UiTheme};
use egui::{Event, PointerButton, Pos2, RawInput};
use std::collections::HashMap;

mod bind;

#[derive(Default)]
struct State {
    name: String,
    enabled: bool,
    count: i32,
    writes: usize,
    saved: String,
    blurs: usize,
}
fn builder() -> Builder<State> {
    View::<State>::builder()
        .model(
            "name",
            |s| s.name.clone(),
            |s, v| {
                s.name = v;
                s.writes += 1;
            },
        )
        .model(
            "enabled",
            |s| s.enabled,
            |s, v| {
                s.enabled = v;
                s.writes += 1;
            },
        )
        .bind("count", |s| s.count)
        .bind("disabled", |s| !s.enabled)
        .on("increment", |s| s.count += 1)
        .on("save", |s| s.saved = s.name.clone())
        .on("blur", |s| s.blurs += 1)
}
fn view(template: &str) -> View<State> {
    builder()
        .load(Source::inline("test.ecml", template))
        .unwrap()
}
/// A context in light mode, so views draw with the light theme that [`theme`] returns.
fn light_ctx() -> egui::Context {
    let ctx = egui::Context::default();
    ctx.set_theme(egui::Theme::Light);
    ctx
}
fn theme() -> Theme {
    UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
        .unwrap()
        .light
}
fn frame<S: 'static>(
    ctx: &egui::Context,
    view: &mut View<S>,
    state: &mut S,
    events: Vec<Event>,
    multi: bool,
) {
    let output = ctx.run_ui(
        RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(600.0, 500.0),
            )),
            ..Default::default()
        },
        |ui| {
            view.show(ui, state);
            if multi && ui.ctx().current_pass_index() == 0 {
                ui.ctx().request_discard("ECML multipass test");
            }
        },
    );
    if multi {
        assert_eq!(output.platform_output.num_completed_passes, 2);
    }
    output.drop_without_applying_deltas();
}
fn click(ctx: &egui::Context, view: &mut View<State>, state: &mut State, id: &str) {
    let pos = view.response(id).unwrap().rect.center();
    click_at(ctx, view, state, pos);
}
fn click_at<S: 'static>(ctx: &egui::Context, view: &mut View<S>, state: &mut S, pos: Pos2) {
    for pressed in [true, false] {
        frame(
            ctx,
            view,
            state,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            true,
        );
    }
}

#[test]
fn strict_schema_and_types_have_source_locations() {
    for (source, message) in [
        ("<input />", "unknown component 'input'"),
        ("<text_edit e-model=\"enabled\" />", "takes String"),
        ("<switch e-model=\"disabled\" />", "read-only"),
        ("<switch />", "unknown binding"),
        ("<text nope=\"1\" />", "unknown attribute"),
        ("<layout item_spacing.x=\"NaN\" />", "is not a number"),
        ("<text size=\"giant\" />", "must be one of"),
        ("<button @click=\"missing\" />", "unknown handler"),
        ("<button :disabled=\"count\" />", "takes bool"),
        ("<text>{{missing}}</text>", "unknown binding"),
        (
            "<layout><text id=\"a\"/><text id=\"a\"/></layout>",
            "unique",
        ),
        ("<text><button /></text>", "only layout"),
        ("<layout>lost text</layout>", "text content"),
        ("<text id=\"a\" id=\"b\" />", "duplicate attribute"),
        ("<text>{{ name </text>", "unclosed"),
        ("<text></button>", "expected </text>"),
        ("<text/><text/>", "one root"),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.file, "bad.ecml");
        assert_eq!(error.line, 2);
    }
    assert!(
        builder()
            .bind("name", |_| String::new())
            .load(Source::inline("x", "<text/>"))
            .err()
            .unwrap()
            .message
            .contains("duplicate binding")
    );
}

#[test]
fn clicks_and_model_edits_submit_once_across_passes() {
    let ctx = light_ctx();
    let mut view = view(
        "<layout><text_edit id=\"name\" e-model=\"name\" width=\"200.0\"/><switch id=\"toggle\" e-model=\"enabled\"/><button id=\"click\" @click=\"increment\">Add</button><button id=\"save\" @click=\"save\">Save</button></layout>",
    );
    let mut state = State::default();
    for _ in 0..2 {
        frame(&ctx, &mut view, &mut state, vec![], true);
    }
    click(&ctx, &mut view, &mut state, "click");
    assert_eq!(state.count, 1);
    click(&ctx, &mut view, &mut state, "toggle");
    assert!(state.enabled);
    assert_eq!(state.writes, 1);
    view.response("name").unwrap().request_focus();
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::Text("abc".into())],
        true,
    );
    assert_eq!(state.name, "abc");
    assert_eq!(state.writes, 2);
    click(&ctx, &mut view, &mut state, "save");
    assert_eq!(state.saved, "abc");
}

#[test]
fn explicit_identity_keeps_focus_cursor_and_instance_isolation() {
    let ctx = light_ctx();
    let initial = "<layout><text_edit id=\"name\" e-model=\"name\" width=\"200.0\"/></layout>";
    let mut a = view(initial);
    let mut state = State::default();
    frame(&ctx, &mut a, &mut state, vec![], false);
    let id = a.response("name").unwrap().id;
    a.response("name").unwrap().request_focus();
    frame(
        &ctx,
        &mut a,
        &mut state,
        vec![Event::Text("abc".into())],
        true,
    );
    let cursor = egui::text_edit::TextEditState::load(&ctx, id)
        .unwrap()
        .cursor
        .char_range();
    a.replace("<layout><text>Inserted before</text><layout main_dir=\"left_to_right\"><text_edit id=\"name\" e-model=\"name\" width=\"200.0\"/></layout></layout>");
    frame(&ctx, &mut a, &mut state, vec![], true);
    assert_eq!(a.response("name").unwrap().id, id);
    assert!(a.response("name").unwrap().has_focus());
    assert_eq!(
        egui::text_edit::TextEditState::load(&ctx, id)
            .unwrap()
            .cursor
            .char_range(),
        cursor
    );
    frame(
        &ctx,
        &mut a,
        &mut state,
        vec![Event::Text("d".into())],
        true,
    );
    assert_eq!(state.name, "abcd");
    let mut b = view(initial);
    let mut other = State::default();
    ctx.run_ui(Default::default(), |ui| {
        a.show(ui, &mut state);
        b.show(ui, &mut other);
    })
    .drop_without_applying_deltas();
    assert_ne!(
        a.response("name").unwrap().id,
        b.response("name").unwrap().id
    );
    assert!(!b.response("name").unwrap().has_focus());
    assert_eq!(other.name, "");
}

#[test]
fn replacement_is_atomic_at_frame_boundary_and_errors_recover() {
    let ctx = light_ctx();
    let mut v = view("<button id=\"old\" @click=\"increment\">Old</button>");
    let mut state = State {
        count: 7,
        ..Default::default()
    };
    ctx.run_ui(Default::default(), |ui| {
        v.show(ui, &mut state);
        assert!(v.response("old").is_some());
        if ui.ctx().current_pass_index() == 0 {
            v.replace("<button id=\"new\" @click=\"increment\">New</button>");
            ui.ctx().request_discard("replacement test");
        }
    })
    .drop_without_applying_deltas();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.response("new").is_some());
    v.replace("<input />");
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.last_error().is_some());
    assert!(v.response("new").is_some());
    assert_eq!(state.count, 7);
    v.replace("<button id=\"fixed\" @click=\"increment\">Fixed</button>");
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.last_error().is_none());
    assert!(v.response("fixed").is_some());
    assert_eq!(state.count, 7);
}

#[test]
fn boolean_disable_and_entities_work() {
    let ctx = light_ctx();
    let mut view = view(
        "<button id=\"click\" :disabled=\"!enabled\" @click=\"increment\">&lt;{{count}} &amp; test&gt;</button>",
    );
    let mut state = State::default();
    frame(&ctx, &mut view, &mut state, vec![], false);
    click(&ctx, &mut view, &mut state, "click");
    assert_eq!(state.count, 0);
    state.enabled = true;
    frame(&ctx, &mut view, &mut state, vec![], false);
    click(&ctx, &mut view, &mut state, "click");
    assert_eq!(state.count, 1);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn watcher_wakes_idle_ui_handles_atomic_save_and_keeps_latest() {
    use std::{
        fs,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
        time::{Duration, Instant},
    };
    let dir = std::env::temp_dir().join(format!(
        "ecml-test-{}-{}",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    static NEXT_FILE: AtomicUsize = AtomicUsize::new(0);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("view.ecml");
    fs::write(&path, "<text>old</text>").unwrap();
    let mut view = builder().load(Source::file(&path)).unwrap();
    let ctx = light_ctx();
    let mut state = State::default();
    let wakes = Arc::new(AtomicUsize::new(0));
    let counter = wakes.clone();
    ctx.set_request_repaint_callback(move |_| {
        counter.fetch_add(1, Ordering::Relaxed);
    });
    for _ in 0..4 {
        frame(&ctx, &mut view, &mut state, vec![], false);
    }
    let before = wakes.load(Ordering::Relaxed);
    fs::write(
        dir.join("save.tmp"),
        "<text_edit id=\"latest\" e-model=\"name\" />",
    )
    .unwrap();
    fs::rename(dir.join("save.tmp"), &path).unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while wakes.load(Ordering::Relaxed) == before && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        wakes.load(Ordering::Relaxed) > before,
        "watcher must wake without show polling"
    );
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.response("latest").is_some());
    fs::write(&path, "<input/>").unwrap();
    std::thread::sleep(Duration::from_millis(350));
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.last_error().is_some());
    assert!(view.response("latest").is_some());
    for n in 0..8 {
        fs::write(&path, format!("<button id=\"v{n}\">new</button>")).unwrap();
    }
    std::thread::sleep(Duration::from_millis(350));
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.last_error().is_none());
    assert!(view.response("v7").is_some());
    drop(view);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn dotted_attributes_are_strict_and_aliases_are_rejected() {
    let parsed = parser::parse(
        "<layout\n item_spacing.x = '8'\titem_spacing.y=\"12\"/>",
        "spacing.ecml",
    )
    .unwrap();
    assert_eq!(parsed.root().attrs["item_spacing.x"].value, "8");
    assert_eq!(parsed.root().attrs["item_spacing.y"].value, "12");
    for name in [
        ".x",
        "item_spacing.",
        "item_spacing..x",
        "item_spacing.1",
        "a.b[x]",
        "a.b[]",
        "a.b[0",
        "a.[0]",
        "a.b[0]c",
        "a.b[0][1]",
    ] {
        assert!(
            parser::parse(&format!("<layout {name}=\"8\"/>"), "bad.ecml").is_err(),
            "{name}"
        );
    }
    for attribute in [
        "gap=\"8\"",
        "gap_x=\"8\"",
        "item_spacing_x=\"8\"",
        "item_spacing.z=\"8\"",
        "align=\"min\"",
        "wrap=\"true\"",
        "direction=\"left_to_right\"",
        "set_width=\"100.0\"",
    ] {
        let error = builder()
            .load(Source::inline(
                "bad.ecml",
                format!("<layout\n  {attribute}/>"),
            ))
            .err()
            .unwrap();
        assert!(error.message.contains("unknown attribute"), "{error}");
        assert_eq!((error.line, error.column), (2, 3));
    }
    for tag in ["row", "column"] {
        assert!(
            builder()
                .load(Source::inline("bad.ecml", format!("<{tag}/>")))
                .is_err()
        );
    }
    for direction in ["horizontal", "vertical", "rtl"] {
        assert!(
            builder()
                .load(Source::inline(
                    "bad.ecml",
                    format!("<layout main_dir=\"{direction}\"/>")
                ))
                .is_err()
        );
    }
    for value in ["-1", "NaN", "inf"] {
        assert!(
            builder()
                .load(Source::inline(
                    "bad.ecml",
                    format!("<layout item_spacing.y=\"{value}\"/>")
                ))
                .is_err()
        );
    }
    assert!(
        parser::parse(
            "<layout item_spacing.x='1' item_spacing.x='2'/>",
            "bad.ecml"
        )
        .is_err()
    );
    assert!(
        builder()
            .load(Source::inline("bad.ecml", "<button item_spacing.x='8'/>"))
            .is_err()
    );
}

#[test]
fn layout_spacing_inherits_per_axis_and_does_not_leak() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout item_spacing.x="31.0" item_spacing.y="19.0">
        <layout main_dir="left_to_right" item_spacing.x="7.0">
            <button id="a">A</button><button id="b">B</button>
        </layout>
        <layout main_dir="left_to_right">
            <button id="c">C</button><button id="d">D</button>
        </layout>
    </layout>"#,
    );
    let mut defaults =
        view(r#"<layout><button id="a">A</button><button id="b">B</button></layout>"#);
    let mut horizontal = view(
        r#"<layout main_dir="left_to_right"><button id="a">A</button><button id="b">B</button></layout>"#,
    );
    let mut state = State::default();
    ctx.run_ui(Default::default(), |ui| {
        ui.spacing_mut().item_spacing = egui::vec2(13.0, 17.0);
        v.show(ui, &mut state);
        let rect = |id| v.response(id).unwrap().rect;
        assert!((rect("b").left() - rect("a").right() - 7.0).abs() < 0.1);
        assert!((rect("d").left() - rect("c").right() - 31.0).abs() < 0.1);
        assert!((rect("c").top() - rect("a").bottom() - 19.0).abs() < 0.1);
        assert_eq!(ui.spacing().item_spacing, egui::vec2(13.0, 17.0));
        defaults.show(ui, &mut state);
        assert!(
            (defaults.response("b").unwrap().rect.top()
                - defaults.response("a").unwrap().rect.bottom()
                - 17.0)
                .abs()
                < 0.1
        );
        horizontal.show(ui, &mut state);
        assert!(
            (horizontal.response("b").unwrap().rect.left()
                - horizontal.response("a").unwrap().rect.right()
                - 13.0)
                .abs()
                < 0.1
        );
        assert_eq!(ui.spacing().item_spacing, egui::vec2(13.0, 17.0));
    })
    .drop_without_applying_deltas();
}

#[test]
fn error_window_can_be_disabled_while_last_error_remains() {
    let windows = |show_window: bool| {
        let ctx = light_ctx();
        let mut v = builder()
            .error_window(show_window)
            .load(Source::inline("test.ecml", "<text>Ok</text>"))
            .unwrap();
        let mut state = State::default();
        v.replace("<input />");
        frame(&ctx, &mut v, &mut state, vec![], false);
        assert!(v.last_error().is_some());
        ctx.memory(|m| {
            m.layer_ids()
                .filter(|layer| layer.order == egui::Order::Middle)
                .count()
        })
    };
    assert_eq!(windows(true), 1);
    assert_eq!(windows(false), 0);
}

// ---- e-for ----

#[derive(Clone)]
struct Todo {
    id: u32,
    title: String,
    done: bool,
}
#[derive(Default)]
struct Todos {
    todos: Vec<Todo>,
    hide_done: bool,
    selected: Option<u32>,
    draft: String,
    removed: Vec<u32>,
    /// `done` values seen by a row getter drawn after the row's checkbox.
    seen: std::cell::RefCell<Vec<bool>>,
}
fn todo(id: u32, title: &str) -> Todo {
    Todo {
        id,
        title: title.into(),
        done: false,
    }
}
fn todos() -> Builder<Todos> {
    View::<Todos>::builder()
        .model("draft", |s| s.draft.clone(), |s, v| s.draft = v)
        .model("hide_done", |s| s.hide_done, |s, v| s.hide_done = v)
        .bind("count", |s| s.todos.len() as i64)
        .list(
            "todos",
            |s| Box::new(s.todos.iter().filter(move |t| !(s.hide_done && t.done))),
            |s, id| s.todos.iter_mut().find(|t| t.id == *id),
            |t| t.id,
            |row| {
                row.model("done", |t| t.done, |t, v| t.done = v)
                    .model("title", |t| t.title.clone(), |t, v| t.title = v)
                    .bind("label", |_, t| format!("#{} {}", t.id, t.title))
                    .bind("selected", |s, t| s.selected == Some(t.id))
                    .bind("probe", |s, t| {
                        s.seen.borrow_mut().push(t.done);
                        String::new()
                    })
                    .on("remove", |s, id| {
                        s.removed.push(*id);
                        s.todos.retain(|t| t.id != *id);
                    })
                    .on("select", |s, id| s.selected = Some(*id))
            },
        )
}
const ROWS: &str = r#"<layout>
    <layout e-for="todo in todos" id="row" main_dir="left_to_right">
        <checkbox id="done" e-model="todo.done" />
        <text>{{ todo.probe }}</text>
        <text_edit id="title" e-model="todo.title" width="120.0" />
        <button id="remove" :disabled="todo.selected" @click="todo.remove">Remove</button>
        <button id="select" @click="todo.select">{{ todo.label }}</button>
    </layout>
    <text_edit id="draft" e-model="draft" width="120.0" />
</layout>"#;
fn todo_view(template: &str) -> View<Todos> {
    todos()
        .load(Source::inline("todos.ecml", template))
        .unwrap()
}
fn row_click(ctx: &egui::Context, view: &mut View<Todos>, state: &mut Todos, id: &str, key: u32) {
    let pos = view.row_response(id, &key).unwrap().rect.center();
    click_at(ctx, view, state, pos);
}

#[test]
fn rows_follow_the_iterator_and_row_handlers_get_their_key_once() {
    let ctx = light_ctx();
    let mut view = todo_view(ROWS);
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b"), todo(3, "c")],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    for key in [1, 2, 3] {
        assert!(view.row_response("remove", &key).is_some());
    }
    // Loop controls are not exposed through the root lookup.
    assert!(view.response("remove").is_none());
    assert!(view.response("draft").is_some());
    row_click(&ctx, &mut view, &mut state, "remove", 2);
    assert_eq!(state.removed, [2]);
    assert_eq!(state.todos.iter().map(|t| t.id).collect::<Vec<_>>(), [1, 3]);
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.row_response("remove", &2).is_none());
    // Row bindings may read the whole state.
    row_click(&ctx, &mut view, &mut state, "select", 3);
    assert_eq!(state.selected, Some(3));
    // `selected` disables removing row 3 only.
    frame(&ctx, &mut view, &mut state, vec![], false);
    row_click(&ctx, &mut view, &mut state, "remove", 3);
    assert_eq!(state.removed, [2]);
    // Rust filters the rows.
    state.todos[0].done = true;
    state.hide_done = true;
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.row_response("remove", &1).is_none());
    assert!(view.row_response("remove", &3).is_some());
}

#[test]
fn loop_writes_commit_after_the_loop_and_rows_read_old_values_until_then() {
    let ctx = light_ctx();
    let mut view = todo_view(ROWS);
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    state.seen.borrow_mut().clear();
    row_click(&ctx, &mut view, &mut state, "done", 2);
    assert!(state.todos[1].done);
    assert!(!state.todos[0].done);
    // The press frame draws nothing new; on the release frame the first pass draws
    // row 2's probe after its checkbox but before the commit, so it still sees false.
    // The second pass then shows the committed value.
    let seen = state.seen.borrow().clone();
    assert_eq!(&seen[seen.len() - 4..], [false, false, false, true]);
    // A row text edit writes through the key lookup.
    view.row_response("title", &1).unwrap().request_focus();
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::Text("!".into())],
        true,
    );
    assert_eq!(state.todos[0].title, "a!");
    assert_eq!(state.todos[1].title, "b");
}

#[test]
fn row_identity_follows_the_key_when_rows_move() {
    let ctx = light_ctx();
    let mut view = todo_view(ROWS);
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    let id = view.row_response("title", &2).unwrap().id;
    assert_ne!(id, view.row_response("title", &1).unwrap().id);
    view.row_response("title", &2).unwrap().request_focus();
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::Text("x".into())],
        true,
    );
    // Insert before and reorder: row 2 keeps its id and focus.
    state.todos.insert(0, todo(9, "new"));
    state.todos.swap(1, 2);
    frame(&ctx, &mut view, &mut state, vec![], true);
    let moved = view.row_response("title", &2).unwrap();
    assert_eq!(moved.id, id);
    assert!(moved.has_focus());
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::Text("y".into())],
        true,
    );
    assert_eq!(state.todos[1].title, "bxy");
    assert_eq!(state.todos[0].title, "new");
}

#[test]
fn duplicate_keys_render_the_first_row_and_report_until_fixed() {
    let ctx = light_ctx();
    let mut view = todos()
        .error_window(false)
        .load(Source::inline("todos.ecml", ROWS))
        .unwrap();
    let mut state = Todos {
        todos: vec![todo(1, "first"), todo(1, "second"), todo(2, "b")],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    let error = view.last_error().unwrap();
    assert!(
        error.message.contains("list 'todos' has duplicate key 1"),
        "{error}"
    );
    assert_eq!((error.file.as_str(), error.line), ("todos.ecml", 2));
    assert!(view.row_response("remove", &2).is_some());
    state.seen.borrow_mut().clear();
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert_eq!(state.seen.borrow().len(), 2, "the duplicate row is skipped");
    state.todos.remove(1);
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.last_error().is_none());
}

#[test]
fn root_writes_inside_a_loop_are_buffered_too() {
    let ctx = light_ctx();
    let mut view = todo_view(
        r#"<layout><layout e-for="t in todos"><text_edit id="d" e-model="draft" width="120.0" /><text>{{ draft }}</text></layout></layout>"#,
    );
    let mut state = Todos {
        todos: vec![todo(1, "a")],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    view.row_response("d", &1).unwrap().request_focus();
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::Text("hi".into())],
        true,
    );
    assert_eq!(state.draft, "hi");
}

#[test]
fn checkbox_edits_a_root_bool_model() {
    let ctx = light_ctx();
    let mut v = view(r#"<checkbox id="c" e-model="enabled">Enabled {{ count }}</checkbox>"#);
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    click(&ctx, &mut v, &mut state, "c");
    assert!(state.enabled);
    assert_eq!(state.writes, 1);
}

#[test]
fn a_computed_model_reads_a_calculation_and_writes_through_its_setter() {
    // "All done": read as a calculation, written by applying it to every todo.
    let builder = todos().model(
        "all_done",
        |s| s.todos.iter().all(|t| t.done),
        |s, v| s.todos.iter_mut().for_each(|t| t.done = v),
    );
    let mut v = builder
        .load(Source::inline(
            "test.ecml",
            r#"<checkbox id="all" e-model="all_done" />"#,
        ))
        .unwrap();
    let ctx = light_ctx();
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    state.todos[0].done = true;
    let all = |v: &mut View<Todos>, state: &mut Todos| {
        let pos = v.response("all").unwrap().rect.center();
        click_at(&ctx, v, state, pos);
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    all(&mut v, &mut state);
    assert!(state.todos.iter().all(|t| t.done));
    all(&mut v, &mut state);
    assert!(state.todos.iter().all(|t| !t.done));
}

#[test]
fn loop_errors_have_source_locations() {
    for (source, message) in [
        (r#"<text e-for="t in todos" />"#, "root element"),
        (
            r#"<layout><text e-for="t in missing" /></layout>"#,
            "unknown list 'missing'",
        ),
        (
            r#"<layout><text e-for="t of todos" /></layout>"#,
            "<alias> in <list>",
        ),
        (
            r#"<layout><text e-for="t in" /></layout>"#,
            "<alias> in <list>",
        ),
        (
            r#"<layout><text e-for="t.x in todos" /></layout>"#,
            "plain names",
        ),
        (
            r#"<layout><text e-for="draft in todos" /></layout>"#,
            "collides",
        ),
        (
            r#"<layout><text e-for="todos in todos" /></layout>"#,
            "collides",
        ),
        (
            r#"<layout><text>{{ t.label }}</text></layout>"#,
            "not a loop alias",
        ),
        (
            r#"<layout><text e-for="t in todos" /><text>{{ t.label }}</text></layout>"#,
            "not a loop alias",
        ),
        (
            r#"<layout><text e-for="t in todos">{{ t.nope }}</text></layout>"#,
            "unknown row binding 'nope'",
        ),
        (
            r#"<layout><button e-for="t in todos" @click="t.nope" /></layout>"#,
            "unknown handler 't.nope'",
        ),
        (
            r#"<layout><checkbox e-for="t in todos" e-model="t.selected" /></layout>"#,
            "read-only",
        ),
        (
            r#"<layout><checkbox e-for="t in todos" e-model="t.title" /></layout>"#,
            "takes bool",
        ),
        (
            r#"<layout><text e-for="t in todos">{{ todos }}</text></layout>"#,
            "unknown binding 'todos'",
        ),
        (
            r#"<layout><layout e-for="t in todos"><text e-for="t in todos" /></layout></layout>"#,
            "outer alias",
        ),
        (
            r#"<layout><layout e-for="t in todos"><text e-for="u in t.missing" /></layout></layout>"#,
            "unknown row list 'missing' for 't'",
        ),
        (
            r#"<layout><text e-for="u in t.items" /></layout>"#,
            "not a loop alias",
        ),
        (
            r#"<layout><layout e-for="t in todos"><text id="a" /><text id="a" /></layout></layout>"#,
            "unique",
        ),
    ] {
        let error = todos()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
    for (builder, message) in [
        (todos().bind("todos", |_| 1), "collides"),
        (
            todos().list(
                "more",
                |s| Box::new(s.todos.iter()),
                |s, id| s.todos.iter_mut().find(|t| t.id == *id),
                |t| t.id,
                |row| row.bind("x", |_, _| 1).bind("x", |_, _| 2),
            ),
            "duplicate row binding 'x'",
        ),
    ] {
        let error = builder.load(Source::inline("x", "<text/>")).err().unwrap();
        assert!(error.message.contains(message), "{error}");
    }
}

// ---- nested e-for ----

#[derive(Clone)]
struct Item {
    id: u32,
    label: String,
    done: bool,
}
#[derive(Default)]
struct Groups {
    groups: Vec<(String, Vec<Item>)>,
    removed: Vec<(String, u32)>,
    /// `(group, done)` seen by an item getter drawn after the item's checkbox.
    seen: std::cell::RefCell<Vec<(String, bool)>>,
}
fn item(id: u32, label: &str) -> Item {
    Item {
        id,
        label: label.into(),
        done: false,
    }
}
fn groups() -> Builder<Groups> {
    View::<Groups>::builder().list(
        "groups",
        |s| Box::new(s.groups.iter()),
        |s, name| s.groups.iter_mut().find(|g| g.0 == *name),
        |g| g.0.clone(),
        |group| {
            group
                .bind("name", |_, g| g.0.clone())
                .bind("size", |_, g| g.1.len() as i64)
                .list(
                    "items",
                    |_, g| Box::new(g.1.iter()),
                    |g, id| g.1.iter_mut().find(|i| i.id == *id),
                    |i| i.id,
                    |item| {
                        item.model("done", |i| i.done, |i, v| i.done = v)
                            .bind("label", |_, i| i.label.clone())
                            .bind("probe", |s, i| {
                                let group = s
                                    .groups
                                    .iter()
                                    .find(|g| g.1.iter().any(|j| j.id == i.id))
                                    .map_or(String::new(), |g| g.0.clone());
                                s.seen.borrow_mut().push((group, i.done));
                                String::new()
                            })
                            .on("remove", |s, (group, id)| {
                                s.removed.push((group.clone(), *id));
                                if let Some(g) = s.groups.iter_mut().find(|g| g.0 == *group) {
                                    g.1.retain(|i| i.id != *id);
                                }
                            })
                    },
                )
        },
    )
}
const GROUPS: &str = r#"<layout>
    <layout e-for="group in groups" id="group">
        <text>{{ group.name }} ({{ group.size }})</text>
        <layout e-for="item in group.items" id="item" main_dir="left_to_right">
            <checkbox id="done" e-model="item.done">{{ item.label }} in {{ group.name }}</checkbox>
            <text>{{ item.probe }}</text>
            <button id="remove" @click="item.remove">Remove</button>
        </layout>
    </layout>
</layout>"#;
fn group_view() -> View<Groups> {
    groups()
        .error_window(false)
        .load(Source::inline("groups.ecml", GROUPS))
        .unwrap()
}
fn group_click(
    ctx: &egui::Context,
    view: &mut View<Groups>,
    state: &mut Groups,
    id: &str,
    key: u32,
) {
    let pos = view.row_response(id, &key).unwrap().rect.center();
    click_at(ctx, view, state, pos);
}

#[test]
fn nested_loops_write_through_parents_and_handlers_get_the_key_path() {
    let ctx = light_ctx();
    let mut view = group_view();
    let mut state = Groups {
        groups: vec![
            ("fruit".into(), vec![item(1, "apple"), item(2, "pear")]),
            ("veg".into(), vec![item(3, "leek")]),
        ],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    for key in [1, 2, 3] {
        assert!(view.row_response("done", &key).is_some());
    }
    // Inner rows reach their own registrations and the outer alias.
    state.seen.borrow_mut().clear();
    group_click(&ctx, &mut view, &mut state, "done", 3);
    assert!(state.groups[1].1[0].done);
    assert!(!state.groups[0].1.iter().any(|i| i.done));
    // Buffered until the outermost loop ends: the release frame's first pass still
    // sees false for item 3, and its second pass sees the committed value.
    let seen = state.seen.borrow().clone();
    let leek: Vec<_> = seen
        .iter()
        .filter(|(g, _)| g == "veg")
        .map(|s| s.1)
        .collect();
    assert_eq!(&leek[leek.len() - 2..], [false, true]);
    group_click(&ctx, &mut view, &mut state, "remove", 2);
    assert_eq!(state.removed, [("fruit".to_owned(), 2)]);
    assert_eq!(state.groups[0].1.len(), 1);
    assert!(view.last_error().is_none());
}

#[test]
fn nested_identity_and_duplicates_are_per_parent() {
    let ctx = light_ctx();
    let mut view = group_view();
    let mut state = Groups {
        groups: vec![
            ("a".into(), vec![item(1, "x"), item(1, "dup")]),
            ("b".into(), vec![item(2, "y")]),
        ],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    let error = view.last_error().unwrap();
    assert!(
        error.message.contains("list 'items' has duplicate key 1"),
        "{error}"
    );
    assert_eq!(error.line, 4);
    // The same child key under another parent is not a duplicate.
    state.groups[0].1.pop();
    state.groups[1].1.push(item(1, "also x"));
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.last_error().is_none());
    // Moving a group keeps its rows' identity.
    let before = view.row_response("remove", &2).unwrap().id;
    state.groups.swap(0, 1);
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert_eq!(view.row_response("remove", &2).unwrap().id, before);
}

#[test]
fn three_levels_pass_the_full_key_path() {
    type Tree = (Vec<(u32, Vec<(u32, Vec<u32>)>)>, Vec<((u32, u32), u32)>);
    let mut view = View::<Tree>::builder()
        .list(
            "a",
            |s| Box::new(s.0.iter()),
            |s, k| s.0.iter_mut().find(|x| x.0 == *k),
            |x| x.0,
            |a| {
                a.list(
                    "b",
                    |_, x| Box::new(x.1.iter()),
                    |x, k| x.1.iter_mut().find(|y| y.0 == *k),
                    |y| y.0,
                    |b| {
                        b.list(
                            "c",
                            |_, y| Box::new(y.1.iter()),
                            |y, k| y.1.iter_mut().find(|z| **z == *k),
                            |z| *z,
                            |c| {
                                c.bind("value", |_, z| *z as i64)
                                    .on("pick", |s, path| s.1.push(*path))
                            },
                        )
                    },
                )
            },
        )
        .load(Source::inline(
            "tree.ecml",
            r#"<layout><layout e-for="x in a"><layout e-for="y in x.b"><button e-for="z in y.c" id="pick" @click="z.pick">{{ z.value }}</button></layout></layout></layout>"#,
        ))
        .unwrap();
    let ctx = light_ctx();
    let mut state: Tree = (
        vec![(1, vec![(10, vec![100, 101])]), (2, vec![(20, vec![200])])],
        vec![],
    );
    frame(&ctx, &mut view, &mut state, vec![], false);
    let pos = view.row_response("pick", &200u32).unwrap().rect.center();
    click_at(&ctx, &mut view, &mut state, pos);
    assert_eq!(state.1, [((2, 20), 200)]);
}

// ---- e-if and fragment ----

#[test]
fn conditional_chains_draw_the_first_true_branch() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
    <switch id="toggle" e-model="enabled" />
    <!-- comments may sit inside a chain -->
    <button e-if="enabled" id="on">On</button>
    <!-- between branches -->
    <button e-else-if="!enabled" id="off">Off</button>
    <button e-else id="never">Never</button>
    <text id="after">after</text>
</layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.response("on").is_none());
    assert!(v.response("off").is_some());
    assert!(v.response("never").is_none());
    click(&ctx, &mut v, &mut state, "toggle");
    assert!(state.enabled);
    assert!(v.response("on").is_some());
    assert!(v.response("off").is_none());
}

#[test]
fn hidden_branches_allocate_no_space() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout><switch id="toggle" e-model="enabled" /><button e-if="enabled" id="b">B</button><text id="after">after</text></layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    let gap = v.response("after").unwrap().rect.min.y - v.response("toggle").unwrap().rect.max.y;
    assert!(gap <= 10.0, "hidden button left a gap of {gap}");
    state.enabled = true;
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.response("after").unwrap().rect.min.y >= v.response("b").unwrap().rect.max.y);
}

#[test]
fn a_false_root_condition_draws_nothing() {
    let ctx = light_ctx();
    let mut v = view(r#"<text e-if="enabled" id="t">shown</text>"#);
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.response("t").is_none());
    state.enabled = true;
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.response("t").is_some());
}

#[test]
fn fragments_draw_children_into_the_parent_layout() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout main_dir="left_to_right">
    <button id="a">A</button>
    <template e-if="enabled"><button id="b">B</button><button id="c">C</button></template>
</layout>"#,
    );
    let mut state = State {
        enabled: true,
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    let [a, b, c] = ["a", "b", "c"].map(|id| v.response(id).unwrap().rect);
    assert_eq!((a.min.y, b.min.y, c.min.y), (a.min.y, a.min.y, a.min.y));
    assert!(a.max.x < b.min.x && b.max.x < c.min.x);
    // A root fragment draws several top-level elements into the host Ui.
    let mut v = view(r#"<template><text id="x">1</text><text id="y">2</text></template>"#);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.response("x").unwrap().rect.max.y <= v.response("y").unwrap().rect.min.y);
}

#[test]
fn conditions_and_fragments_work_inside_loops() {
    let ctx = light_ctx();
    let mut view = todo_view(
        r#"<layout main_dir="left_to_right">
    <template e-for="t in todos" id="rows">
        <button e-if="t.selected" id="sel">{{ t.label }}</button>
        <button e-else id="pick" @click="t.select">{{ t.label }}</button>
    </template>
</layout>"#,
    );
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        selected: Some(2),
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.row_response("sel", &2).is_some());
    assert!(view.row_response("sel", &1).is_none());
    let pick = view.row_response("pick", &1).unwrap().rect;
    // Fragment rows stay in the parent's row.
    assert_eq!(pick.min.y, view.row_response("sel", &2).unwrap().rect.min.y);
    row_click(&ctx, &mut view, &mut state, "pick", 1);
    assert_eq!(state.selected, Some(1));
    assert!(view.row_response("sel", &1).is_some());
    assert!(view.row_response("pick", &2).is_some());
}

#[test]
fn conditional_errors_have_source_locations() {
    for (source, message) in [
        ("<text e-else />", "the root has none"),
        ("<text e-else-if=\"enabled\" />", "the root has none"),
        ("<layout><text e-else /></layout>", "must directly follow"),
        (
            "<layout><text e-if=\"enabled\" /><text /><text e-else /></layout>",
            "must directly follow",
        ),
        (
            "<layout><text e-if=\"enabled\" /><text e-else /><text e-else /></layout>",
            "must directly follow",
        ),
        (
            "<layout><text e-if=\"\" /></layout>",
            "needs a registered bool name",
        ),
        (
            "<layout><text e-if=\"!\" /></layout>",
            "needs a registered bool name",
        ),
        ("<layout><text e-if=\"count\" /></layout>", "takes bool"),
        (
            "<layout><text e-if=\"nope\" /></layout>",
            "unknown binding 'nope'",
        ),
        (
            "<layout><text e-if=\"enabled\" e-else /></layout>",
            "only one of",
        ),
        (
            "<layout><text e-else=\"x\" /></layout>",
            "e-else takes no value",
        ),
        (
            "<layout><text disabled /></layout>",
            "unknown attribute 'disabled'",
        ),
        (
            "<layout><text e-if=\"enabled\" e-for=\"t in todos\" /></layout>",
            "cannot be combined with e-for",
        ),
        ("<template size=\"sm\" />", "unknown attribute 'size'"),
        ("<template>loose text</template>", "text content"),
        (
            "<layout><text e-if=\"enabled\" id=\"a\" /><text e-else id=\"a\" /></layout>",
            "unique",
        ),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

// ---- text_edit events and focus ----

fn key(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}
fn focused(v: &View<State>, id: &str) -> bool {
    v.response(id).is_some_and(|r| r.has_focus())
}

#[test]
fn each_focus_loss_fires_one_text_edit_handler() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout><text_edit id="t" e-model="name" width="200.0" @submit="save" @cancel="increment" @blur="blur" /><button id="other">Other</button></layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    v.response("t").unwrap().request_focus();
    // Text and Enter in one frame: the edit is written before the handler runs.
    frame(
        &ctx,
        &mut v,
        &mut state,
        vec![Event::Text("abc".into()), key(egui::Key::Enter)],
        true,
    );
    assert_eq!(state.saved, "abc");
    assert_eq!((state.count, state.blurs), (0, 0));
    // @submit keeps focus so the next entry can be typed straight away.
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(focused(&v, "t"));
    frame(&ctx, &mut v, &mut state, vec![key(egui::Key::Escape)], true);
    assert_eq!((state.count, state.blurs), (1, 0));
    assert!(!focused(&v, "t"));
    v.response("t").unwrap().request_focus();
    frame(&ctx, &mut v, &mut state, vec![], false);
    click(&ctx, &mut v, &mut state, "other");
    assert_eq!((state.count, state.blurs), (1, 1));
    assert_eq!(state.saved, "abc", "submit ran once");
}

#[test]
fn focus_loss_without_a_specific_handler_fires_blur() {
    let ctx = light_ctx();
    let mut v = view(r#"<text_edit id="t" e-model="name" width="200.0" @blur="blur" />"#);
    let mut state = State::default();
    for k in [egui::Key::Enter, egui::Key::Escape] {
        frame(&ctx, &mut v, &mut state, vec![], false);
        v.response("t").unwrap().request_focus();
        frame(&ctx, &mut v, &mut state, vec![], false);
        frame(&ctx, &mut v, &mut state, vec![key(k)], true);
    }
    assert_eq!(state.blurs, 2);
    // Without @submit, Enter keeps egui's behavior and ends editing.
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(!focused(&v, "t"));
}

#[test]
fn autofocus_focuses_a_control_when_it_appears() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout><switch id="toggle" e-model="enabled" /><text_edit e-if="enabled" id="t" e-model="name" width="200.0" autofocus="true" /></layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    click(&ctx, &mut v, &mut state, "toggle");
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(focused(&v, "t"), "focused when its branch appears");
    // It is not focused again on every frame once the user leaves it.
    frame(&ctx, &mut v, &mut state, vec![key(egui::Key::Escape)], true);
    for _ in 0..2 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    assert!(!focused(&v, "t"));
    // Hiding and showing it again focuses it again.
    state.enabled = false;
    frame(&ctx, &mut v, &mut state, vec![], false);
    state.enabled = true;
    for _ in 0..2 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    assert!(focused(&v, "t"));
    // On the View's first show too.
    let mut v = view(r#"<text_edit id="t" e-model="name" autofocus="true" />"#);
    for _ in 0..2 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    assert!(focused(&v, "t"));
}

#[test]
fn row_text_edit_events_reach_row_handlers() {
    let ctx = light_ctx();
    let mut view = todo_view(
        r#"<layout><layout e-for="todo in todos" id="row"><text_edit id="title" e-model="todo.title" width="120.0" @submit="todo.select" @blur="todo.remove" /></layout></layout>"#,
    );
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    view.row_response("title", &2).unwrap().request_focus();
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::Text("!".into()), key(egui::Key::Enter)],
        true,
    );
    assert_eq!(state.selected, Some(2));
    assert_eq!(state.todos[1].title, "b!");
    assert!(state.removed.is_empty());
}

#[test]
fn text_edit_event_errors_have_source_locations() {
    for (source, message) in [
        (
            r#"<text_edit e-model="name" @submit="missing" />"#,
            "unknown handler 'missing'",
        ),
        (
            r#"<text_edit e-model="name" @blur="t.save" />"#,
            "not a loop alias",
        ),
        (
            r#"<text_edit e-model="name" autofocus="yes" />"#,
            "must be one of",
        ),
        (
            r#"<switch e-model="enabled" @blur="save" />"#,
            "unknown attribute '@blur'",
        ),
        (
            r#"<button @submit="save">x</button>"#,
            "unknown attribute '@submit'",
        ),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[test]
fn a_focus_loss_fires_once_with_single_pass_frames() {
    // egui's lost_focus() stays true for two frames; with one pass per frame (as on
    // the web) that must still fire a single handler.
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout><button id="other">Other</button><text_edit id="t" e-model="name" width="200.0" @cancel="increment" @blur="blur" /></layout>"#,
    );
    let mut state = State::default();
    let focus = |v: &mut View<State>, state: &mut State| {
        v.response("t").unwrap().request_focus();
        frame(&ctx, v, state, vec![], false);
        frame(&ctx, v, state, vec![], false);
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    focus(&mut v, &mut state);
    frame(
        &ctx,
        &mut v,
        &mut state,
        vec![key(egui::Key::Escape)],
        false,
    );
    for _ in 0..3 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    assert_eq!((state.count, state.blurs), (1, 0));
    // Clicking a control drawn before the field: focus moves before the field draws.
    focus(&mut v, &mut state);
    let pos = v.response("other").unwrap().rect.center();
    for pressed in [true, false] {
        let events = vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            },
        ];
        frame(&ctx, &mut v, &mut state, events, false);
    }
    for _ in 0..3 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    assert_eq!((state.count, state.blurs), (1, 1));
}

/// What one drawn text looks like: its color and its underline and strikethrough.
#[derive(Debug, PartialEq)]
struct Drawn {
    color: egui::Color32,
    underline: egui::Stroke,
    strikethrough: egui::Stroke,
}
/// Draws one frame and returns the drawn text by content.
fn drawn(view: &mut View<State>, state: &mut State) -> HashMap<String, Drawn> {
    let ctx = light_ctx();
    let mut output = ctx.run_ui(
        RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(600.0, 500.0),
            )),
            ..Default::default()
        },
        |ui| view.show(ui, state),
    );
    output.textures_delta.clear();
    let mut found = HashMap::new();
    for clipped in output.shapes {
        if let egui::Shape::Text(shape) = clipped.shape {
            let format = &shape.galley.job.sections[0].format;
            let color = if format.color == egui::Color32::PLACEHOLDER {
                shape.fallback_color
            } else {
                format.color
            };
            found.insert(
                shape.galley.text().to_owned(),
                Drawn {
                    color,
                    underline: format.underline,
                    strikethrough: format.strikethrough,
                },
            );
        }
    }
    found
}

#[test]
fn styling_attributes_take_constants_and_conditional_expressions() {
    let mut view = view(
        r#"<layout>
            <text :color="enabled ? $theme.colors.red.l6 : $theme.colors.gray.l6"
                  :strikethrough="enabled" underline="true">Task</text>
            <text color="$theme.colors.fg.base">Plain</text>
            <button :variant="!enabled ? 'ghost' : 'solid'" color="$theme.colors.red">Go</button>
            <button id="sized" :size="enabled ? 'lg' : disabled ? 'xs' : 'md'">Size</button>
        </layout>"#,
    );
    let t = theme();
    let line = |color| egui::Stroke::new(1.0, color);
    let mut state = State::default();
    let off = drawn(&mut view, &mut state);
    assert_eq!(
        off["Task"],
        Drawn {
            color: t.colors.gray.l6,
            underline: line(t.colors.gray.l6),
            strikethrough: egui::Stroke::NONE,
        }
    );
    assert_eq!(off["Plain"].color, t.colors.fg.base);
    // A ghost button's text uses the scale's normal color.
    assert_eq!(off["Go"].color, t.colors.red.l6);
    assert_eq!(
        view.response("sized").unwrap().rect.height(),
        t.button.xs.min_height
    );

    state.enabled = true;
    let on = drawn(&mut view, &mut state);
    assert_eq!(
        on["Task"],
        Drawn {
            color: t.colors.red.l6,
            underline: line(t.colors.red.l6),
            strikethrough: line(t.colors.red.l6),
        }
    );
    // A solid button's text uses the scale's foreground.
    assert_eq!(on["Go"].color, t.colors.red.foreground);
    assert_eq!(
        view.response("sized").unwrap().rect.height(),
        t.button.lg.min_height
    );
    assert!(view.last_error().is_none());
}

#[test]
fn styling_expression_errors_have_source_locations() {
    for (source, message) in [
        ("<text :color=\"gray\" />", "expected a quoted value"),
        ("<text color=\"gray.l6\" />", "is not a color"),
        (
            "<text color=\"$theme.colors.gray.l11\" />",
            "unknown theme color",
        ),
        (
            "<text color=\"$theme.colors.gray\" />",
            "unknown theme color",
        ),
        (
            "<text color=\"$theme.text_size.md\" />",
            "colors are $theme.colors",
        ),
        (
            "<text color=\"$theme.colors.fg.base\" :color=\"$theme.colors.fg.base\" />",
            "cannot combine",
        ),
        (
            "<button color=\"$theme.colors.gray.l6\" />",
            "unknown color scale",
        ),
        ("<button variant=\"$theme.colors.red\" />", "must be one of"),
        (
            "<button :variant=\"enabled ? 'big' : 'solid'\" />",
            "must be one of",
        ),
        (
            "<button :variant=\"count ? 'ghost' : 'solid'\" />",
            "takes bool",
        ),
        (
            "<button :variant=\"nope ? 'ghost' : 'solid'\" />",
            "unknown binding 'nope'",
        ),
        ("<button :variant=\"enabled ? 'ghost'\" />", "expected ':'"),
        ("<button :variant=\"'ghost' : 'solid'\" />", "unexpected"),
        (
            "<button :variant=\"enabled ? ghost : 'solid'\" />",
            "expected a quoted value",
        ),
        (
            "<button :variant=\"? 'ghost' : 'solid'\" />",
            "needs a registered bool name",
        ),
        ("<text :strikethrough=\"count\" />", "takes bool"),
        ("<text underline=\"yes\" />", "must be one of"),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[test]
fn text_click_events_fire_like_egui_and_make_the_text_unselectable() {
    let log = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let (clicks, doubles) = (log.clone(), log.clone());
    let mut v = builder()
        .on("clicked", move |_| clicks.borrow_mut().push("click"))
        .on("double_clicked", move |_| {
            doubles.borrow_mut().push("double")
        })
        .load(Source::inline(
            "test.ecml",
            r#"<layout>
                <text id="both" @click="clicked" @double_click="double_clicked">Both</text>
                <text id="plain">Plain</text>
            </layout>"#,
        ))
        .unwrap();
    let ctx = light_ctx();
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    // Text with events senses clicks; plain text keeps egui's default.
    assert!(v.response("both").unwrap().sense.senses_click());
    let plain = v.response("plain").unwrap();
    assert!(!plain.sense.senses_click() || plain.sense.senses_drag());
    let pos = v.response("both").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert_eq!(*log.borrow(), ["click"]);
    // The second release is a click and a double click, in that order, as in browsers.
    click_at(&ctx, &mut v, &mut state, pos);
    assert_eq!(*log.borrow(), ["click", "click", "double"]);
    assert!(v.last_error().is_none());
}

#[test]
fn text_double_click_reaches_row_handlers() {
    let ctx = light_ctx();
    let mut view = todo_view(
        r#"<layout>
            <text e-for="todo in todos" id="label" @double_click="todo.select">{{ todo.title }}</text>
        </layout>"#,
    );
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    // A single click does not select.
    row_click(&ctx, &mut view, &mut state, "label", 2);
    assert_eq!(state.selected, None);
    row_click(&ctx, &mut view, &mut state, "label", 2);
    assert_eq!(state.selected, Some(2));
}

#[test]
fn text_event_errors_have_source_locations() {
    for (source, message) in [
        ("<text @double_click=\"missing\" />", "unknown handler"),
        ("<text @click=\"\" />", "unknown handler"),
        (
            "<switch e-model=\"enabled\" @double_click=\"save\" />",
            "unknown attribute",
        ),
        ("<button @double_click=\"save\" />", "unknown attribute"),
        ("<text @dblclick=\"save\" />", "unknown attribute"),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

/// Draws one frame with the pointer at `pointer` and returns the painted texts.
fn painted<S: 'static>(
    ctx: &egui::Context,
    view: &mut View<S>,
    state: &mut S,
    pointer: Pos2,
) -> Vec<String> {
    let mut output = ctx.run_ui(
        RawInput {
            events: vec![Event::PointerMoved(pointer)],
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(600.0, 500.0),
            )),
            ..Default::default()
        },
        |ui| view.show(ui, state),
    );
    output.textures_delta.clear();
    output
        .shapes
        .into_iter()
        .filter_map(|clipped| match clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

#[test]
fn contains_pointer_follows_each_row_and_visible_keeps_the_space() {
    let ctx = light_ctx();
    let mut view = todo_view(
        r#"<layout>
            <layout e-for="todo in todos" id="row" main_dir="left_to_right">
                <text id="title">{{ todo.title }}</text>
                <button id="remove" :visible="$contains_pointer.row">Delete {{ todo.title }}</button>
            </layout>
        </layout>"#,
    );
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    let away = Pos2::new(590.0, 490.0);
    let texts = painted(&ctx, &mut view, &mut state, away);
    assert!(!texts.iter().any(|t| t.starts_with("Delete")), "{texts:?}");
    // A hidden button keeps its space and does not respond.
    let hidden = view.row_response("remove", &2).unwrap().clone();
    assert!(hidden.rect.width() > 0.0 && !hidden.enabled());
    let over_b = view.row_response("title", &2).unwrap().rect.center();
    let texts = painted(&ctx, &mut view, &mut state, over_b);
    assert!(texts.contains(&"Delete b".to_owned()), "{texts:?}");
    assert!(!texts.contains(&"Delete a".to_owned()), "{texts:?}");
    assert!(view.row_response("remove", &2).unwrap().enabled());
    assert_eq!(view.row_response("remove", &2).unwrap().rect, hidden.rect);
    // Moving onto the button keeps the row hovered, unlike egui's hovered().
    let over_button = hidden.rect.center();
    let texts = painted(&ctx, &mut view, &mut state, over_button);
    assert!(texts.contains(&"Delete b".to_owned()), "{texts:?}");
    assert!(view.last_error().is_none());
}

#[test]
fn an_earlier_element_can_follow_a_later_one_a_frame_late() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout main_dir="left_to_right">
            <text :visible="$contains_pointer.target" :color="!$contains_pointer.target ? $theme.colors.gray.l6 : $theme.colors.red.l6">Hint</text>
            <button id="target">Target</button>
            <template visible="false"><text>Hidden</text></template>
        </layout>"#,
    );
    let mut state = State::default();
    let away = Pos2::new(590.0, 490.0);
    let texts = painted(&ctx, &mut v, &mut state, away);
    assert!(!texts.contains(&"Hint".to_owned()));
    assert!(!texts.contains(&"Hidden".to_owned()));
    let target = v.response("target").unwrap().rect.center();
    // The hint is drawn before the target, so it reads the target's last area.
    let texts = painted(&ctx, &mut v, &mut state, target);
    assert!(texts.contains(&"Hint".to_owned()), "{texts:?}");
    assert!(!texts.contains(&"Hidden".to_owned()));
    let texts = painted(&ctx, &mut v, &mut state, away);
    assert!(!texts.contains(&"Hint".to_owned()));
    assert!(v.last_error().is_none());
}

#[test]
fn contains_pointer_and_visible_errors_have_source_locations() {
    for (source, message) in [
        (
            "<text e-if=\"$contains_pointer.nope\" />",
            "no element has id 'nope'",
        ),
        ("<text e-if=\"$hovered.x\" id=\"x\" />", "unknown built-in"),
        (
            "<text e-if=\"$contains_pointer.\" />",
            "no element has id ''",
        ),
        (
            "<layout><template id=\"f\"><text /></template><text e-if=\"$contains_pointer.f\" /></layout>",
            "has no area of its own",
        ),
        ("<text visible=\"maybe\" />", "must be one of"),
        (
            "<text visible=\"false\" :visible=\"enabled\" />",
            "cannot combine",
        ),
        ("<text :visible=\"count\" />", "takes bool"),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
    // A row element is not one element outside its loop, or in another loop.
    for source in [
        r#"<layout><text e-for="todo in todos" id="row" /><text e-if="$contains_pointer.row" /></layout>"#,
        r#"<layout><text e-for="todo in todos" id="row" /><layout e-for="other in todos"><text e-if="$contains_pointer.row" /></layout></layout>"#,
    ] {
        let error = todos()
            .load(Source::inline("bad.ecml", source))
            .err()
            .expect(source);
        assert!(error.message.contains("not one element here"), "{error}");
    }
}

#[test]
fn an_inner_row_reads_its_own_outer_row() {
    let ctx = light_ctx();
    let mut view = groups()
        .load(Source::inline(
            "groups.ecml",
            r#"<layout>
                <layout e-for="group in groups" id="group">
                    <text id="name">{{ group.name }}</text>
                    <text e-for="item in group.items" :visible="$contains_pointer.group">{{ group.name }} {{ item.label }}</text>
                </layout>
            </layout>"#,
        ))
        .unwrap();
    let mut state = Groups {
        groups: vec![
            ("a".into(), vec![item(1, "x")]),
            ("b".into(), vec![item(2, "y")]),
        ],
        removed: vec![],
        seen: Default::default(),
    };
    painted(&ctx, &mut view, &mut state, Pos2::new(590.0, 490.0));
    let over_b = view
        .row_response("name", &"b".to_owned())
        .unwrap()
        .rect
        .center();
    let texts = painted(&ctx, &mut view, &mut state, over_b);
    assert!(texts.contains(&"b y".to_owned()), "{texts:?}");
    assert!(!texts.contains(&"a x".to_owned()), "{texts:?}");
}

#[test]
fn conditions_join_with_and_binding_tighter_than_or() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <text e-if="enabled && disabled">Both</text>
            <text e-if="disabled || enabled && disabled">Off</text>
            <text e-if="!enabled && !disabled || enabled">On</text>
            <text :color="$contains_pointer.target ? $theme.colors.red.l6 : $theme.colors.fg.base">Tom & Jerry &amp; co</text>
            <button id="target">Target</button>
        </layout>"#,
    );
    let away = Pos2::new(590.0, 490.0);
    let mut state = State::default();
    let texts = painted(&ctx, &mut v, &mut state, away);
    assert!(texts.contains(&"Off".to_owned()), "{texts:?}");
    assert!(!texts.contains(&"On".to_owned()) && !texts.contains(&"Both".to_owned()));
    // A bare '&' is literal, as in HTML; entities still decode.
    assert!(texts.contains(&"Tom & Jerry & co".to_owned()), "{texts:?}");
    state.enabled = true;
    let texts = painted(&ctx, &mut v, &mut state, away);
    assert!(texts.contains(&"On".to_owned()), "{texts:?}");
    assert!(!texts.contains(&"Off".to_owned()) && !texts.contains(&"Both".to_owned()));
    for (source, message) in [
        ("<text e-if=\"(enabled || disabled)\" />", "no parentheses"),
        (
            "<text e-if=\"enabled ||\" />",
            "needs a registered bool name",
        ),
        ("<text e-if=\"enabled && count\" />", "takes bool"),
        (
            "<text e-if=\"$contains_focus.nope\" />",
            "no element has id 'nope'",
        ),
        ("<text>&nbsp;</text>", "unsupported entity"),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[test]
fn contains_focus_lets_the_keyboard_reach_a_hover_only_button() {
    let ctx = light_ctx();
    let mut view = todo_view(
        r#"<layout>
            <layout e-for="todo in todos" id="row" main_dir="left_to_right">
                <checkbox id="done" e-model="todo.done" />
                <button id="remove" :visible="$contains_pointer.row || $contains_focus.row" @click="todo.remove">Delete</button>
            </layout>
        </layout>"#,
    );
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    let enabled =
        |view: &View<Todos>, key: u32| view.row_response("remove", &key).unwrap().enabled();
    let focused =
        |view: &View<Todos>, id: &str, key: u32| view.row_response(id, &key).unwrap().has_focus();
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(!enabled(&view, 1) && !enabled(&view, 2));
    // Tab onto the first checkbox; its row then shows Delete, so the next Tab reaches it.
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![key(egui::Key::Tab)],
        false,
    );
    assert!(focused(&view, "done", 1));
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(enabled(&view, 1) && !enabled(&view, 2));
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![key(egui::Key::Tab)],
        false,
    );
    assert!(focused(&view, "remove", 1));
    // Leaving the row hides its Delete again.
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![key(egui::Key::Tab)],
        false,
    );
    assert!(focused(&view, "done", 2));
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(!enabled(&view, 1) && enabled(&view, 2));
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![key(egui::Key::Tab)],
        false,
    );
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![key(egui::Key::Space)],
        false,
    );
    assert_eq!(state.removed, [2]);
}

#[test]
fn aria_label_names_controls_with_interpolation() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut view = todo_view(
        r#"<layout>
            <switch e-model="hide_done" aria_label="Hide done" />
            <layout e-for="todo in todos" main_dir="left_to_right">
                <checkbox e-model="todo.done" aria_label="{{ todo.title }}" />
                <button aria_label="Delete {{ todo.title }}" @click="todo.remove">Delete</button>
            </layout>
        </layout>"#,
    );
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    let mut output = ctx.run_ui(RawInput::default(), |ui| view.show(ui, &mut state));
    output.textures_delta.clear();
    let nodes: Vec<_> = output
        .platform_output
        .accesskit_update
        .expect("accesskit enabled")
        .nodes;
    let names = |role: Role| -> std::collections::BTreeSet<String> {
        nodes
            .iter()
            .filter(|(_, n)| n.role() == role)
            .map(|(_, n)| n.label().unwrap_or_default().to_owned())
            .collect()
    };
    assert_eq!(
        names(Role::Button),
        ["Delete a".into(), "Delete b".into()].into()
    );
    assert_eq!(names(Role::CheckBox), ["a".into(), "b".into()].into());
    assert_eq!(names(Role::Switch), ["Hide done".into()].into());
    let error = todos()
        .load(Source::inline("bad.ecml", "<text aria_label=\"x\" />"))
        .err()
        .expect("text takes no aria_label");
    assert!(error.message.contains("unknown attribute"), "{error}");
}

/// Draws one frame with `events` and returns the full output.
fn output<S: 'static>(
    ctx: &egui::Context,
    view: &mut View<S>,
    state: &mut S,
    events: Vec<Event>,
) -> egui::FullOutput {
    let mut output = ctx.run_ui(
        RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(600.0, 500.0),
            )),
            ..Default::default()
        },
        |ui| view.show(ui, state),
    );
    output.textures_delta.clear();
    output
}
fn text_shapes(output: &egui::FullOutput) -> HashMap<String, std::sync::Arc<egui::Galley>> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.galley.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn components_take_a_font_family_size_and_weight() {
    use crate::font::{self, FontFace};
    let ctx = light_ctx();
    let hack = egui::FontDefinitions::default().font_data["Hack"]
        .font
        .clone();
    font::add(&ctx, "mono", FontFace::new(hack)).unwrap();
    let mut v = view(
        r#"<layout>
            <button font.family="mono" font.size="20.0">Save</button>
            <badge :font.family="name" font.weight="bold">New</badge>
            <link href="https://example.com" font.family="Mono" font.weight="semi_bold">Docs</link>
            <link href="https://example.com" variant="outline" font.family="mono">Open</link>
            <segmented_control e-model="name" unselected.font.family="mono">
                <choice value="">Any</choice>
                <choice value="b">Other</choice>
            </segmented_control>
            <text font.family="mono">Text</text>
        </layout>"#,
    );
    let mut state = State {
        name: "mono".into(),
        ..Default::default()
    };
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(v.last_error().is_none(), "{:?}", v.last_error());
    let shapes = text_shapes(&out);
    let font = |text: &str| shapes[text].job.sections[0].format.font_id.clone();
    let mono = |weight| font::egui_family(&ctx, Some("mono"), weight, false);
    assert_eq!(font("Save").family, mono(FontWeight::Medium));
    assert_eq!(font("Save").size, 20.0);
    assert_eq!(font("New").family, mono(FontWeight::Bold));
    assert_eq!(font("Docs").family, mono(FontWeight::SemiBold));
    assert_eq!(font("Open").family, mono(FontWeight::Medium));
    assert_eq!(font("Other").family, mono(FontWeight::Medium));
    assert_eq!(font("Text").family, mono(FontWeight::Regular));
    assert_ne!(mono(FontWeight::Medium), egui::FontFamily::Proportional);
    assert!(style_fields("button").contains(&("font.family", "text")));
}

#[test]
fn text_takes_theme_sizes_weight_truncate_and_selectable() {
    let ctx = light_ctx();
    let long = "word ".repeat(60);
    let mut v = view(&format!(
        r#"<layout>
            <text size="sm">Small</text>
            <text :size="enabled ? 'xl' : 'xs'">Toggled</text>
            <text font.weight="bold">Bold</text>
            <text variant="heading" font.weight="regular">Light heading</text>
            <text truncate="true">{long}</text>
            <text id="plain">Plain</text>
            <text id="fixed" selectable="false">Fixed</text>
        </layout>"#
    ));
    let t = theme();
    let mut state = State::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let shapes = text_shapes(&out);
    let font = |text: &str| shapes[text].job.sections[0].format.font_id.clone();
    assert_eq!(font("Small").size, t.text_size.sm);
    assert_eq!(font("Toggled").size, t.text_size.xs);
    let family = |weight| crate::font::egui_family(&ctx, None, weight, false);
    assert_eq!(font("Bold").family, family(FontWeight::Bold));
    // An explicit weight overrides the heading preset's bold, keeping its size.
    assert_eq!(font("Light heading").family, family(FontWeight::Regular));
    assert_eq!(font("Light heading").size, t.text_size.lg);
    assert!(shapes[long.trim()].elided, "truncated to one row");
    // Selectable text senses clicks and drags for selection; selectable="false" does not.
    assert!(v.response("plain").unwrap().sense.senses_drag());
    assert!(!v.response("fixed").unwrap().sense.senses_drag());
    state.enabled = true;
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert_eq!(
        text_shapes(&out)["Toggled"].job.sections[0]
            .format
            .font_id
            .size,
        t.text_size.xl
    );
    assert!(v.last_error().is_none());
}

#[test]
fn text_sizes_apply_variant_then_size_then_font() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <text font.size="21.0" size="sm" variant="heading">Number</text>
            <text font.size="$theme.text_size.xl" size="sm">Token</text>
            <text :font.size="enabled ? $theme.text_size.xs : 33.0">Either</text>
            <text size="sm" variant="heading">Small heading</text>
            <text :variant="enabled ? 'heading' : 'body'">Toggled</text>
            <field label="Label" label_style.variant="heading" label_style.font.size="19.0">
                <text_edit e-model="name" />
            </field>
            <button font.size="$theme.text_size.xl">Button</button>
        </layout>"#,
    );
    let t = theme();
    let mut state = State::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(v.last_error().is_none(), "{:?}", v.last_error());
    let family = |weight| crate::font::egui_family(&ctx, None, weight, false);
    let shapes = text_shapes(&out);
    let font = |text: &str| shapes[text].job.sections[0].format.font_id.clone();
    assert_eq!(font("Number").size, 21.0);
    assert_eq!(font("Number").family, family(FontWeight::Bold));
    assert_eq!(font("Token").size, t.text_size.xl);
    assert_eq!(font("Either").size, 33.0);
    assert_eq!(font("Small heading").size, t.text_size.sm);
    assert_eq!(font("Small heading").family, family(FontWeight::Bold));
    assert_eq!(font("Toggled").size, t.text_size.md);
    assert_eq!(font("Label").size, 19.0);
    assert_eq!(font("Label").family, family(FontWeight::Bold));
    assert_eq!(font("Button").size, t.text_size.xl);
    state.enabled = true;
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let shapes = text_shapes(&out);
    let font = |text: &str| shapes[text].job.sections[0].format.font_id.clone();
    assert_eq!(font("Either").size, t.text_size.xs);
    assert_eq!(font("Toggled").size, t.text_size.lg);

    for (source, message) in [
        (r#"<text size="heading" />"#, "must be one of xxs"),
        (r#"<text size="20.0" />"#, "must be one of xxs"),
        (r#"<text font.size="20" />"#, "is an integer"),
        (r#"<text font.size="-1.0" />"#, "at least 0.0"),
        (r#"<text font.size="sm" />"#, "is not a number"),
        (
            r#"<text font.size="$theme.text_size.xxl" />"#,
            "is not a font size",
        ),
        (
            r#"<layout width="$theme.text_size.md" />"#,
            "is not a number 'width' takes",
        ),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", source))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
    }
}

/// Every shadow a frame draws, as its blurred rectangle.
fn blurred(output: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    let mut rects = rect_shapes(output);
    rects.retain(|rect| rect.blur_width > 0.0);
    rects
}

#[test]
fn frame_shadows_come_from_the_theme_and_single_fields() {
    let ctx = light_ctx();
    let t = theme();
    let draw = |attributes: &str, enabled: bool| {
        let mut v = view(&format!(
            r#"<frame id="f" inner_margin="8" {attributes}><text>Framed</text></frame>"#
        ));
        let mut state = State {
            enabled,
            ..Default::default()
        };
        let out = output(&ctx, &mut v, &mut state, vec![]);
        assert!(v.last_error().is_none(), "{:?}", v.last_error());
        let frame = v.response("f").unwrap().rect;
        (blurred(&out).pop(), frame)
    };
    let expect = |attributes: &str, enabled: bool, shadow: egui::Shadow| {
        let (drawn, frame) = draw(attributes, enabled);
        let drawn = drawn.expect(attributes);
        let wanted = shadow.as_shape(frame, egui::CornerRadius::ZERO);
        assert_eq!(drawn.rect, wanted.rect, "{attributes}");
        assert_eq!(drawn.blur_width, wanted.blur_width, "{attributes}");
        assert_eq!(drawn.fill, wanted.fill, "{attributes}");
    };
    expect(r#"shadow="$theme.shadow.popover""#, false, t.shadow.popover);
    let pick = r#":shadow="enabled ? $theme.shadow.dialog : none""#;
    expect(pick, true, t.shadow.dialog);
    assert!(draw(pick, false).0.is_none(), "none draws no shadow");
    assert!(draw("", false).0.is_none());
    // Single fields apply over the whole shadow, wherever each is written.
    expect(
        r#"shadow.offset[0]="-3" shadow.offset[1]="6" shadow.blur="9" shadow.spread="2"
           shadow.color="$theme.colors.red.l6" shadow="$theme.shadow.dialog""#,
        false,
        egui::Shadow {
            offset: [-3, 6],
            blur: 9,
            spread: 2,
            color: t.colors.red.l6,
        },
    );
    expect(
        r#"shadow="$theme.shadow.dialog" :shadow.blur="enabled ? 4 : 5""#,
        true,
        egui::Shadow {
            blur: 4,
            ..t.shadow.dialog
        },
    );

    for (source, message) in [
        (r#"<frame shadow="popover" />"#, "is not a shadow"),
        (
            r#"<frame shadow="$theme.shadow.card" />"#,
            "is not a shadow",
        ),
        (r#"<frame :shadow="count" />"#, "is not a shadow"),
        (r#"<frame shadow.offset[2]="1" />"#, "unknown attribute"),
        (r#"<frame shadow.offset="1" />"#, "unknown attribute"),
        (r#"<frame shadow.offset[0]="200" />"#, "200"),
        (r#"<frame shadow.spread="-1" />"#, "-1"),
        (
            r#"<frame fill="$theme.shadow.popover" />"#,
            "is not a color",
        ),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", source))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
    }
    assert!(style_fields("card").contains(&("frame.shadow.offset[1]", "i8")));
    assert!(style_fields("frame").contains(&("shadow", "shadow")));
}

#[test]
fn rust_widgets_take_theme_colors_as_props() {
    type Seen = std::rc::Rc<std::cell::RefCell<Vec<(egui::Color32, Option<egui::Color32>)>>>;
    let seen = Seen::default();
    let load = |template: &str| {
        let seen = seen.clone();
        builder()
            .widget("dot", |w| {
                w.prop::<egui::Color32>("color")
                    .prop::<Option<egui::Color32>>("ring")
                    .show(move |ui, cx| {
                        seen.borrow_mut()
                            .push((cx.prop("color"), cx.prop("ring")));
                        ui.label("dot")
                    })
            })
            .load(
                Source::inline("main.ecml", template).with_import(
                    "dot.ecml",
                    "define Props {\n    tint: Color32,\n}\n<x-dot :color=\"tint\" :ring=\"enabled ? tint : none\" />",
                ),
            )
    };
    let mut v = load(
        r#"import Dot from "./dot.ecml"
<layout>
    <x-dot color="$theme.colors.red.l6" />
    <x-dot :color="enabled ? $theme.colors.blue.l6 : $theme.colors.green.l6"
           ring="$theme.colors.fg.base" />
    <x-dot color="$theme.colors.red.l6" ring="none" />
    <Dot tint="$theme.colors.yellow.l6" />
</layout>"#,
    )
    .unwrap();
    let themes = UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json")).unwrap();
    for (mode, t) in [
        (egui::Theme::Light, &themes.light),
        (egui::Theme::Dark, &themes.dark),
    ] {
        let ctx = egui::Context::default();
        ctx.set_theme(mode);
        seen.borrow_mut().clear();
        let mut state = State {
            enabled: true,
            ..Default::default()
        };
        output(&ctx, &mut v, &mut state, vec![]);
        assert!(v.last_error().is_none(), "{:?}", v.last_error());
        let c = &t.colors;
        assert_eq!(
            seen.borrow()[..4],
            [
                (c.red.l6, None),
                (c.blue.l6, Some(c.fg.base)),
                (c.red.l6, None),
                (c.yellow.l6, Some(c.yellow.l6)),
            ]
        );
    }
    for (source, message) in [
        ("<x-dot />", "needs prop 'color' (Color32)"),
        (r#"<x-dot color="none" />"#, "none"),
        (r#"<x-dot color="red" />"#, "is not a color"),
        (
            r#"<x-dot color="$theme.colors.red" />"#,
            "unknown theme color",
        ),
        (r#"<x-dot :color="count" />"#, "count"),
    ] {
        let error = load(source).err().expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
    }
}

#[test]
fn text_follows_selectable_labels_of_the_widget_around_it() {
    let ctx = light_ctx();
    let mut v = builder()
        .widget("press", |w| {
            w.slots(["default"]).show(|ui, cx| {
                ui.scope(|ui| {
                    ui.style_mut().interaction.selectable_labels = false;
                    cx.slot("default", ui);
                })
                .response
            })
        })
        .load(Source::inline(
            "main.ecml",
            r#"<layout>
                <x-press><layout><text id="in">In</text><text id="on" selectable="true">On</text></layout></x-press>
                <text id="out">Out</text>
            </layout>"#,
        ))
        .unwrap();
    output(&ctx, &mut v, &mut State::default(), vec![]);
    let drags = |id: &str| v.response(id).unwrap().sense.senses_drag();
    assert!(!drags("in"));
    assert!(drags("on"));
    assert!(drags("out"));
}

#[test]
fn loading_buttons_and_indeterminate_checkboxes_follow_their_conditions() {
    use egui::accesskit::{Role, Toggled};
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = view(
        r#"<layout>
            <button id="save" :loading="enabled" @click="increment">Save</button>
            <button id="both" loading="true" disabled="true">Both</button>
            <checkbox e-model="enabled" :indeterminate="!enabled" color="$theme.colors.red" />
            <switch e-model="enabled" color="$theme.colors.green" />
        </layout>"#,
    );
    let t = theme();
    let mut state = State::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let nodes = out.platform_output.accesskit_update.clone().unwrap().nodes;
    let checkbox = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::CheckBox)
        .unwrap();
    assert_eq!(checkbox.1.toggled(), Some(Toggled::Mixed));
    let filled = |out: &egui::FullOutput, color| {
        out.shapes
            .iter()
            .any(|clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == color))
    };
    // The indeterminate box is filled with its color scale; the off switch is gray.
    assert!(filled(&out, t.colors.red.l6));
    assert!(v.response("save").unwrap().sense.senses_click());
    // Disabled wins over loading: not focusable either.
    assert!(!v.response("both").unwrap().sense.is_focusable());

    state.enabled = true;
    // The switch animates between colors; a new context starts it at its value.
    let fresh = light_ctx();
    let out = output(&fresh, &mut v, &mut state, vec![]);
    assert!(
        filled(&out, t.colors.green.l6),
        "the on switch uses its scale"
    );
    output(&ctx, &mut v, &mut state, vec![]);
    let save = v.response("save").unwrap().clone();
    assert!(!save.sense.senses_click() && save.sense.is_focusable());
    click(&ctx, &mut v, &mut state, "save");
    assert_eq!(state.count, 0, "a loading button does not fire @click");
    assert!(v.last_error().is_none());
}

#[test]
fn read_only_and_password_text_edits() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = view(
        r#"<layout>
            <text_edit id="name" e-model="name" :read_only="!enabled" autofocus="true"
                       color="$theme.colors.red" @blur="blur" @submit="save" />
            <text_edit id="secret" e-model="name" password
                       password_toggle_aria_label="Show {{ name }}" />
        </layout>"#,
    );
    let mut state = State {
        name: "hunter2".into(),
        ..Default::default()
    };
    output(&ctx, &mut v, &mut state, vec![]);
    output(&ctx, &mut v, &mut state, vec![]);
    assert!(focused(&v, "name"), "read-only fields can still be focused");
    output(&ctx, &mut v, &mut state, vec![Event::Text("x".into())]);
    output(&ctx, &mut v, &mut state, vec![key(egui::Key::Enter)]);
    for _ in 0..2 {
        output(&ctx, &mut v, &mut state, vec![]);
    }
    assert_eq!(
        state.name, "hunter2",
        "typing does not edit a read-only field"
    );
    assert_eq!(
        (state.saved.as_str(), state.blurs),
        ("", 0),
        "read-only fields fire nothing"
    );

    let out = output(&ctx, &mut v, &mut state, vec![]);
    let texts = text_shapes(&out);
    assert_eq!(
        texts.keys().filter(|t| t.as_str() == "hunter2").count(),
        1,
        "only the plain field shows it"
    );
    let nodes = out.platform_output.accesskit_update.clone().unwrap().nodes;
    assert!(
        nodes
            .iter()
            .any(|(_, n)| n.role() == Role::Button && n.label() == Some("Show hunter2")),
        "the toggle name supports interpolation"
    );

    state.enabled = true;
    output(&ctx, &mut v, &mut state, vec![]);
    v.response("name").unwrap().request_focus();
    output(&ctx, &mut v, &mut state, vec![]);
    output(&ctx, &mut v, &mut state, vec![Event::Text("!".into())]);
    assert_eq!(
        state.name, "hunter2!",
        "editable again once the condition is false"
    );
    assert!(v.last_error().is_none());
}

#[test]
fn new_attribute_errors_have_source_locations() {
    for (source, message) in [
        (
            "<text selectable=\"true\" @click=\"increment\" />",
            "never selectable",
        ),
        ("<text font.weight=\"heavy\" />", "must be one of"),
        ("<text size=\"huge\" />", "must be one of"),
        (
            "<text_edit e-model=\"name\" password=\"maybe\" />",
            "must be one of",
        ),
        (
            "<checkbox e-model=\"enabled\" color=\"red\" />",
            "not a color scale",
        ),
        (
            "<switch e-model=\"enabled\" :color=\"enabled ? $theme.colors.red.l6 : $theme.colors.red\" />",
            "color scale",
        ),
        ("<button loading=\"maybe\" />", "must be one of"),
        (
            "<switch e-model=\"enabled\" indeterminate=\"true\" />",
            "unknown attribute",
        ),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[test]
fn true_and_false_are_literals_in_every_condition() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <text e-if="false">Never</text>
            <text e-else-if="!false && true">Always</text>
            <text e-if="enabled || false">Enabled</text>
            <text :color="true ? $theme.colors.red.l6 : $theme.colors.gray.l6">Red</text>
            <button id="off" :disabled="true" @click="increment">Off</button>
            <button id="on" :disabled="!true" :loading="false" @click="increment">On</button>
        </layout>"#,
    );
    let t = theme();
    let mut state = State::default();
    let shown = drawn(&mut v, &mut state);
    assert!(!shown.contains_key("Never") && shown.contains_key("Always"));
    assert!(!shown.contains_key("Enabled"));
    assert_eq!(shown["Red"].color, t.colors.red.l6);
    frame(&ctx, &mut v, &mut state, vec![], false);
    click(&ctx, &mut v, &mut state, "off");
    assert_eq!(state.count, 0);
    click(&ctx, &mut v, &mut state, "on");
    assert_eq!(state.count, 1);
    state.enabled = true;
    assert!(drawn(&mut v, &mut state).contains_key("Enabled"));
    assert!(v.last_error().is_none());
}

#[test]
fn true_false_and_none_cannot_be_registered_or_used_as_aliases() {
    let template = || Source::inline("t.ecml", "<text />");
    let reserved = |error: Error| {
        assert!(error.message.contains("reserved for literals"), "{error}");
    };
    reserved(
        View::<State>::builder()
            .bind("true", |s| s.enabled)
            .load(template())
            .err()
            .expect("a binding named true"),
    );
    reserved(
        View::<State>::builder()
            .bind("none", |s| s.count)
            .load(template())
            .err()
            .expect("a binding named none"),
    );
    reserved(
        View::<State>::builder()
            .on("false", |_| {})
            .load(template())
            .err()
            .expect("a handler named false"),
    );
    reserved(
        todos()
            .load(Source::inline(
                "t.ecml",
                r#"<layout><text e-for="true in todos">x</text></layout>"#,
            ))
            .err()
            .expect("an alias named true"),
    );
}

#[derive(Default)]
struct Liked {
    liked: bool,
    count: i32,
}
fn liked_view(template: &str) -> Result<View<Liked>, Error> {
    use crate::icon::ICONS;
    View::<Liked>::builder()
        .model("liked", |s| s.liked, |s, v| s.liked = v)
        .bind("count", |s| s.count)
        .bind("on", |_| ICONS.eye.clone())
        .bind("off", |_| ICONS.eye_slash.clone())
        .on("like", |s| s.liked = !s.liked)
        .load(Source::inline("liked.ecml", template))
}

#[test]
fn button_icons_come_from_icon_bindings_and_follow_conditions() {
    use crate::icon::ICONS;
    let ctx = light_ctx();
    let mut v = liked_view(
        r#"<layout>
            <button id="plain">Like</button>
            <button id="like" :icon_left="liked ? on : off" @click="like">Like</button>
        </layout>"#,
    )
    .unwrap();
    let mut state = Liked::default();
    // egui registers an icon's bytes when it first draws it.
    let drawn = |icon: &egui::ImageSource<'static>| ctx.try_load_bytes(icon.uri().unwrap()).is_ok();
    frame(&ctx, &mut v, &mut state, vec![], false);
    let (plain, like) = (
        v.response("plain").unwrap().rect.width(),
        v.response("like").unwrap().rect.width(),
    );
    assert!(like > plain, "the icon takes space beside the label");
    assert!(drawn(&ICONS.eye_slash), "liked is false, so the off icon");
    assert!(!drawn(&ICONS.eye), "the on icon is not drawn yet");
    let pos = v.response("like").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert!(state.liked);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(drawn(&ICONS.eye), "the condition now picks the on icon");
    // An icon-only button names itself with aria_label; its label may be bound text.
    let mut only =
        liked_view(r#"<button id="only" :icon_right="on" aria_label="Show">{{ count }}</button>"#)
            .unwrap();
    frame(&ctx, &mut only, &mut state, vec![], false);
    assert!(only.last_error().is_none() && v.last_error().is_none());
}

/// The mean x of the first path painted, the spinner of a loading button or badge.
fn spinner_x(out: &egui::FullOutput) -> Option<f32> {
    out.shapes.iter().find_map(|clipped| match &clipped.shape {
        egui::Shape::Path(path) => {
            Some(path.points.iter().map(|p| p.x).sum::<f32>() / path.points.len() as f32)
        }
        _ => None,
    })
}

#[test]
fn a_badge_with_at_click_is_a_button_and_runs_its_handler() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = liked_view(
        r#"<layout>
            <badge id="tag">Static</badge>
            <badge id="filter" variant="outline" @click="like">Liked: {{ liked }}</badge>
        </layout>"#,
    )
    .unwrap();
    let mut state = Liked::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let nodes = access_nodes(&out);
    let role = |name: &str| {
        nodes
            .iter()
            .find(|n| n.label() == Some(name) || n.value() == Some(name))
            .map(|n| n.role())
    };
    assert_eq!(role("Static"), Some(Role::Label), "a badge alone is text");
    assert_eq!(
        role("Liked: false"),
        Some(Role::Button),
        "@click makes it a button"
    );
    let pos = v.response("filter").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert!(state.liked);
    assert!(v.last_error().is_none());
}

#[test]
fn badges_take_variants_colors_icons_loading_and_style_fields() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let t = theme();
    let mut v = liked_view(
        r#"<layout>
            <badge id="version" variant="outline">v0.4.0</badge>
            <badge id="red" variant="surface" color="$theme.colors.red" :icon_left="on">Deleting</badge>
            <badge id="busy" variant="surface" :loading="liked" spinner_side="end" :icon_right="on">Generating</badge>
            <badge id="tall" min_height="24.0" palette.fill="$theme.colors.blue.l6">Tall</badge>
        </layout>"#,
    )
    .unwrap();
    let mut state = Liked::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(v.last_error().is_none(), "{:?}", v.last_error());
    assert_eq!(v.response("version").unwrap().rect.height(), 20.0);
    assert_eq!(v.response("tall").unwrap().rect.height(), 24.0);
    let rect = |fill: egui::Color32| {
        out.shapes.iter().find_map(|c| match &c.shape {
            egui::Shape::Rect(r) if r.fill == fill => Some(r.clone()),
            _ => None,
        })
    };
    assert!(rect(t.colors.red.l0).is_some(), "a red surface badge");
    assert!(
        rect(t.colors.blue.l6).is_some(),
        "palette.fill overrides the fill"
    );
    let outline = rect(t.colors.bg.base).expect("the outline badge");
    assert_eq!(outline.stroke.color, t.colors.gray.l2);
    assert_eq!(spinner_x(&out), None, "not loading yet");
    let idle = v.response("busy").unwrap().rect;

    state.liked = true;
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let busy = v.response("busy").unwrap().rect;
    assert_eq!(
        busy.width(),
        idle.width(),
        "the spinner replaces the end icon"
    );
    assert!(spinner_x(&out).unwrap() > busy.center().x);
    let nodes = out.platform_output.accesskit_update.unwrap().nodes;
    let label = nodes
        .iter()
        .map(|(_, n)| n)
        .find(|n| n.role() == Role::Label && n.value() == Some("Generating"))
        .expect("a badge reads as its text");
    assert!(label.is_busy());
}

#[test]
fn button_spinner_side_moves_the_spinner_to_the_end() {
    let ctx = light_ctx();
    let mut v = liked_view(
        r#"<button id="save" :loading="liked" spinner_side="end" :icon_right="on">Save</button>"#,
    )
    .unwrap();
    let mut state = Liked::default();
    output(&ctx, &mut v, &mut state, vec![]);
    let idle = v.response("save").unwrap().rect;
    state.liked = true;
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let loading = v.response("save").unwrap().rect;
    assert_eq!(loading.width(), idle.width());
    assert!(spinner_x(&out).unwrap() > loading.center().x);
}

#[test]
fn badge_and_spinner_side_errors() {
    for (source, message) in [
        ("<badge variant=\"ghost\">x</badge>", "variant"),
        ("<button spinner_side=\"middle\">x</button>", "spinner_side"),
        ("<badge spinner_side=\"left\">x</badge>", "spinner_side"),
        ("<badge :icon_left=\"on\" />", "needs aria_label"),
        ("<badge size=\"sm\">x</badge>", "size"),
    ] {
        let error = liked_view(&format!("\n{source}")).err().expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[test]
fn icon_errors_have_source_locations() {
    for (source, message) in [
        ("<button icon_left=\"on\">x</button>", "is not an icon"),
        ("<button :icon_left=\"'on'\">x</button>", "is not an icon"),
        ("<button :icon_left=\"count\">x</button>", "takes icon"),
        (
            "<button :icon_left=\"nope\">x</button>",
            "unknown binding 'nope'",
        ),
        (
            "<button :icon_left=\"liked ? on : count\">x</button>",
            "takes icon",
        ),
        ("<button :icon_left=\"on\" />", "needs aria_label"),
        ("<text>{{ on }}</text>", "cannot be shown as text"),
        ("<text :color=\"on\" />", "is a name"),
    ] {
        let error = liked_view(&format!("\n{source}")).err().expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[test]
fn layouts_take_every_egui_direction_and_max_width() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout cross_align="center">
            <layout main_dir="right_to_left">
                <button id="first">First</button>
                <button id="second">Second</button>
            </layout>
            <layout max_width="200.0">
                <text_edit id="boxed" e-model="name" />
            </layout>
        </layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    let rect = |id: &str| v.response(id).unwrap().rect;
    // Right to left: the first child sits at the right edge, the next to its left.
    assert!(
        (rect("first").right() - 600.0).abs() < 1.0,
        "{:?}",
        rect("first")
    );
    assert!(rect("second").right() < rect("first").left());
    // A capped layout is placed by the parent's cross_align, here centered.
    assert!((rect("boxed").width() - 200.0).abs() < 1.0);
    assert!((rect("boxed").center().x - 300.0).abs() < 1.0);
    assert!(v.last_error().is_none());
}

#[test]
fn a_row_aligns_every_child_on_its_tallest_child() {
    for (align, place) in [
        (
            "center",
            (|r: egui::Rect| r.center().y) as fn(egui::Rect) -> f32,
        ),
        ("max", |r: egui::Rect| r.bottom()),
    ] {
        let ctx = light_ctx();
        let mut v = view(&format!(
            r#"<layout main_dir="left_to_right" cross_align="{align}">
                <checkbox id="small" e-model="enabled" />
                <text_edit id="tall" e-model="name" size="lg" />
                <button id="mid" size="sm">Delete</button>
            </layout>"#
        ));
        let mut state = State::default();
        frame(&ctx, &mut v, &mut state, vec![], false);
        let rect = |id: &str| v.response(id).unwrap().rect;
        // The checkbox comes before the taller text field, and still lines up with it.
        assert!(rect("tall").height() > rect("small").height() + 4.0);
        for id in ["small", "mid"] {
            assert!(
                (place(rect(id)) - place(rect("tall"))).abs() < 1.0,
                "{align} {id}: {:?} beside {:?}",
                rect(id),
                rect("tall")
            );
        }
        assert!(v.last_error().is_none());
    }
}

#[test]
fn bottom_up_layouts_stack_from_the_bottom() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout main_dir="bottom_up">
            <button id="low">Low</button>
            <button id="high">High</button>
        </layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    let rect = |id: &str| v.response(id).unwrap().rect;
    assert!(rect("high").bottom() <= rect("low").top());
}

#[test]
fn cards_frame_their_children_and_separators_draw_lines() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <card id="block" size="sm">
                <text_edit id="inside" e-model="name" />
                <separator />
                <text>Below</text>
            </card>
            <layout main_dir="left_to_right">
                <card :size="enabled ? 'lg' : 'sm'"><button id="small">Small</button></card>
                <separator ratio="0.5" />
            </layout>
        </layout>"#,
    );
    let mut state = State::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let inside = v.response("inside").unwrap().rect;
    // In a vertical parent a card spans the width, less its own padding.
    assert!(
        inside.width() > 500.0 && inside.width() < 600.0,
        "{inside:?}"
    );
    assert!(inside.left() > 0.0, "the card pads its children");
    // In a row it fits its content.
    assert!(v.response("small").unwrap().rect.right() < 300.0);
    let lines = out
        .shapes
        .iter()
        .filter(|c| matches!(c.shape, egui::Shape::LineSegment { .. }))
        .count();
    assert!(lines >= 2, "both separators draw a line");
    assert!(v.last_error().is_none());
}

#[test]
fn frames_take_egui_frame_fields_and_keep_the_parent_layout() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout><frame id="box" outer_margin="4" inner_margin="6" inner_margin.left="10"
                fill="$theme.colors.gray.l1" stroke.width="2.0" stroke.color="$theme.colors.red.l6"
                corner_radius="8" corner_radius.se="0">
            <button id="a">A</button>
        </frame>
        <layout main_dir="left_to_right">
            <frame :fill="enabled ? $theme.colors.blue.l2 : $theme.colors.gray.l2">
                <button id="left">Left</button>
                <button id="right">Right</button>
            </frame>
        </layout></layout>"#,
    );
    let mut state = State::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let a = v.response("a").unwrap().rect;
    // outer_margin, the stroke, then inner_margin (left overridden), as egui's total_margin.
    assert!((a.left() - 16.0).abs() < 0.5, "{a:?}");
    assert!((a.top() - 12.0).abs() < 0.5, "{a:?}");
    // The frame's response covers it all, outer margin included, like egui's.
    let frame = v.response("box").unwrap().rect;
    assert!(
        frame.left().abs() < 0.5 && frame.top().abs() < 0.5,
        "{frame:?}"
    );
    assert!(
        (frame.bottom() - (a.bottom() + 12.0)).abs() < 0.5,
        "{frame:?}"
    );
    // No layout of its own: inside a row, children still go left to right.
    let (left, right) = (
        v.response("left").unwrap().rect,
        v.response("right").unwrap().rect,
    );
    assert!(right.left() > left.right() && (right.top() - left.top()).abs() < 0.5);
    let theme = theme();
    let rects: Vec<_> = out
        .shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Rect(r) => Some(r.clone()),
            _ => None,
        })
        .collect();
    let boxed = rects
        .iter()
        .find(|r| r.fill == theme.colors.gray.l1)
        .expect("the frame paints its fill");
    assert_eq!(boxed.stroke.width, 2.0);
    assert_eq!(boxed.stroke.color, theme.colors.red.l6);
    assert_eq!(
        boxed.corner_radius,
        egui::CornerRadius {
            nw: 8,
            ne: 8,
            sw: 8,
            se: 0
        }
    );
    assert!(
        rects.iter().any(|r| r.fill == theme.colors.gray.l2),
        ":fill follows state"
    );
    assert!(v.last_error().is_none());
}

#[test]
fn layouts_and_cards_report_their_response() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout id="outer" max_width="300.0">
            <card id="card" size="sm"><button id="inside">Inside</button></card>
        </layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    let outer = v.response("outer").unwrap().rect;
    let card = v.response("card").unwrap().rect;
    let inside = v.response("inside").unwrap().rect;
    assert!((outer.width() - 300.0).abs() < 1.0, "{outer:?}");
    assert!(outer.contains_rect(card) && card.contains_rect(inside));
    assert!(card.height() > inside.height(), "the card adds its padding");
}

#[test]
fn layout_card_and_separator_errors_have_source_locations() {
    for (source, message) in [
        ("<layout main_dir=\"up\" />", "must be one of"),
        ("<layout wrap=\"true\" />", "unknown attribute"),
        ("<layout max_width=\"-1.0\" />", "must be at least 0.0"),
        ("<card size=\"xl\" />", "must be one of"),
        ("<card>Loose text</card>", "text content is only allowed"),
        ("<separator ratio=\"2.0\" />", "must be from 0.0 to 1.0"),
        (
            "<separator><text /></separator>",
            "only layout, frame, template, slot, card, scroll_area, virtual_list, form, dialog, drawer and components",
        ),
        (
            "<layout direction=\"left_to_right\" />",
            "unknown attribute",
        ),
        (
            "<layout cross_justify=\"yes\" />",
            "must be one of true, false",
        ),
        (
            "<layout main_align=\"start\" />",
            "must be one of min, center, max",
        ),
        ("<layout opacity=\"1.5\" />", "must be from 0.0 to 1.0"),
        ("<layout min_height=\"100\" />", "write 100.0"),
        ("<frame padding=\"4\" />", "unknown attribute"),
        ("<frame inner_margin=\"200\" />", "integer from -128 to 127"),
        ("<frame inner_margin.top=\"1.5\" />", "is a float"),
        ("<frame corner_radius.nw=\"-1\" />", "integer from 0 to 255"),
        ("<frame fill=\"red\" />", "is not a color"),
        ("<frame stroke.width=\"-1.0\" />", "must be at least 0.0"),
        ("<frame main_dir=\"left_to_right\" />", "unknown attribute"),
        ("<frame>Loose text</frame>", "text content is only allowed"),
    ] {
        let error = builder()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[derive(Default)]
struct Metrics {
    name: String,
    compact: bool,
    pad: i8,
    radius: u8,
    gap: f32,
    width: f32,
    hint: String,
    draft: String,
}
fn metrics() -> Builder<Metrics> {
    View::<Metrics>::builder()
        .model("name", |s| s.name.clone(), |s, v| s.name = v)
        .model("compact", |s| s.compact, |s, v| s.compact = v)
        .bind("pad", |s| s.pad)
        .bind("radius", |s| s.radius)
        .bind("gap", |s| s.gap)
        .bind("width", |s| s.width)
        .bind("hint", |s| s.hint.clone())
        .model("draft", |s| s.draft.clone(), |s, v| s.draft = v)
}
fn metrics_view(template: &str) -> View<Metrics> {
    metrics()
        .load(Source::inline("metrics.ecml", template))
        .unwrap()
}

#[test]
fn numeric_literals_and_bindings_take_the_egui_field_type_exactly() {
    for source in [
        r#"<frame inner_margin="-4" outer_margin="4_i8" corner_radius="5u8" stroke.width="1.5e1" />"#,
        r#"<layout item_spacing.x="8." item_spacing.y="1_000.0_f32" max_width="320.0" />"#,
        r#"<frame :inner_margin.top="pad" :corner_radius="compact ? 2 : radius" :stroke.width="gap" />"#,
        r#"<separator :ratio="compact ? 0.5 : 1.0" />"#,
    ] {
        metrics()
            .load(Source::inline("ok.ecml", source))
            .unwrap_or_else(|e| panic!("{source}: {e}"));
    }
    for (source, message) in [
        (
            r#"<frame inner_margin="5_i32" />"#,
            "is i32, but this attribute takes i8",
        ),
        (r#"<frame inner_margin="1.0" />"#, "is a float"),
        (r#"<layout item_spacing.y="8" />"#, "write 8.0"),
        (
            r#"<layout max_width="8_i8" />"#,
            "is i8, but this attribute takes f32",
        ),
        (r#"<frame corner_radius="-1" />"#, "integer from 0 to 255"),
        (
            r#"<frame inner_margin="128" />"#,
            "integer from -128 to 127",
        ),
        (r#"<frame :inner_margin="'4'" />"#, "write numbers unquoted"),
        (
            r#"<frame inner_margin="pad" />"#,
            ":inner_margin=\"pad\" for a binding",
        ),
        (
            r#"<frame :inner_margin.top="gap" />"#,
            "has type f32, but this attribute takes i8",
        ),
        (
            r#"<frame :corner_radius="pad" />"#,
            "has type i8, but this attribute takes u8",
        ),
        (
            r#"<layout :max_width="pad" />"#,
            "has type i8, but this attribute takes f32",
        ),
        (
            r#"<separator :ratio="compact ? 2.0 : 1.0" />"#,
            "must be from 0.0 to 1.0",
        ),
        (
            r#"<frame inner_margin="4" :inner_margin="pad" />"#,
            "cannot combine",
        ),
    ] {
        let error = metrics()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[test]
fn numeric_bindings_set_frame_and_layout_fields_each_pass() {
    let ctx = light_ctx();
    let mut v = metrics_view(
        r#"<layout :item_spacing.y="compact ? 0.0 : gap">
            <frame id="box" :inner_margin.top="pad" :inner_margin.left="compact ? 0 : pad">
                <button id="a">A</button>
            </frame>
            <button id="b">B</button>
        </layout>"#,
    );
    let mut state = Metrics {
        pad: 20,
        gap: 30.0,
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    let rect = |v: &View<Metrics>, id: &str| v.response(id).unwrap().rect;
    assert!(
        (rect(&v, "a").top() - 20.0).abs() < 0.5,
        "{:?}",
        rect(&v, "a")
    );
    assert!(
        (rect(&v, "a").left() - 20.0).abs() < 0.5,
        "{:?}",
        rect(&v, "a")
    );
    let gap = rect(&v, "b").top() - rect(&v, "box").bottom();
    assert!((gap - 30.0).abs() < 0.5, "{gap}");
    // Bindings are read each pass, and conditions pick literals or bindings.
    state.pad = 4;
    state.compact = true;
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(
        (rect(&v, "a").top() - 4.0).abs() < 0.5,
        "{:?}",
        rect(&v, "a")
    );
    assert!(rect(&v, "a").left().abs() < 0.5, "{:?}", rect(&v, "a"));
    assert!((rect(&v, "b").top() - rect(&v, "box").bottom()).abs() < 0.5);
    assert!(v.last_error().is_none());
}

#[test]
fn f32_bindings_outside_the_egui_range_are_clamped_and_reported() {
    let ctx = light_ctx();
    let mut v = metrics_view(
        "<layout>\n    <text_edit id=\"t\" e-model=\"name\" :width=\"width\" />\n</layout>",
    );
    let mut state = Metrics {
        width: -5.0,
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    let error = v.last_error().expect("a negative width is reported");
    assert!(
        error.message.contains("':width' is -5.0") && error.message.contains("drawn as 0.0"),
        "{error}"
    );
    assert_eq!((error.line, error.column), (2, 38), "{error}");
    state.width = f32::NAN;
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.last_error().is_some_and(|e| e.message.contains("NaN")));
    // Fixing the value clears the report on the next pass.
    state.width = 150.0;
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.last_error().is_none());
    assert!((v.response("t").unwrap().rect.width() - 150.0).abs() < 1.0);
}

#[test]
fn text_attributes_take_quoted_text_bindings_and_conditions() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = metrics_view(
        r#"<layout>
            <button :aria_label="compact ? 'Short {{ name }}' : 'It\'s {{ name }}'">x</button>
            <switch e-model="compact" :aria_label="hint" />
            <text_edit e-model="draft" :hint_text="compact ? '$5 off' : '{{ name }}?'" />
        </layout>"#,
    );
    let mut state = Metrics {
        name: "Ann".into(),
        hint: "Compact".into(),
        ..Default::default()
    };
    let mut labels = |state: &mut Metrics| {
        let mut output = ctx.run_ui(RawInput::default(), |ui| v.show(ui, state));
        output.textures_delta.clear();
        let nodes = output.platform_output.accesskit_update.unwrap().nodes;
        let label = |role: Role| {
            nodes
                .iter()
                .find(|(_, n)| n.role() == role)
                .and_then(|(_, n)| n.label())
                .unwrap_or_default()
                .to_owned()
        };
        let texts: Vec<String> = output
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect();
        (label(Role::Button), label(Role::Switch), texts)
    };
    let (button, switch, texts) = labels(&mut state);
    assert_eq!(button, "It's Ann");
    assert_eq!(switch, "Compact");
    assert!(texts.iter().any(|t| t == "Ann?"), "{texts:?}");
    state.compact = true;
    let (button, _, texts) = labels(&mut state);
    assert_eq!(button, "Short Ann");
    assert!(texts.iter().any(|t| t == "$5 off"), "{texts:?}");
    for (source, message) in [
        (
            r#"<text_edit e-model="name" :hint_text="$theme.colors.red" />"#,
            "is not text",
        ),
        (
            r#"<text_edit e-model="name" :hint_text="'{{ nope }}'" />"#,
            "unknown binding 'nope'",
        ),
        (r#"<button :aria_label="4">x</button>"#, "is not text"),
        (
            r#"<button aria_label="a" :aria_label="hint">x</button>"#,
            "cannot combine",
        ),
    ] {
        let error = metrics()
            .load(Source::inline("bad.ecml", format!("\n{source}")))
            .err()
            .expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

#[test]
fn layouts_take_egui_ui_sizing() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <layout id="sized" width="200.0" height="120.0"><text>A</text></layout>
            <layout id="grown" min_width="100.0" min_height="150.0"><text>B</text></layout>
            <layout id="row" main_dir="left_to_right" take_available_width="true">
                <button>X</button>
            </layout>
            <layout id="capped" max_width="80.0" max_height="30.0"><text>C</text></layout>
        </layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    let rect = |id: &str| v.response(id).unwrap().rect;
    assert!(
        (rect("sized").width() - 200.0).abs() < 0.5,
        "{:?}",
        rect("sized")
    );
    assert!(
        (rect("sized").height() - 120.0).abs() < 0.5,
        "{:?}",
        rect("sized")
    );
    assert!(rect("grown").width() >= 100.0 && rect("grown").height() >= 150.0);
    assert!(
        (rect("row").width() - 600.0).abs() < 0.5,
        "{:?}",
        rect("row")
    );
    assert!(rect("capped").width() <= 80.0 && rect("capped").height() <= 30.0);
    assert!(v.last_error().is_none());
}

#[test]
fn layouts_take_every_egui_layout_field() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <layout id="wrap" main_dir="left_to_right" main_wrap="true" max_width="120.0">
                <button id="w1">One</button><button>Two</button>
                <button>Three</button><button id="w4">Four</button>
            </layout>
            <layout cross_justify="true"><button id="wide">Wide</button></layout>
            <layout id="centered" height="200.0" main_justify="true" main_align="center">
                <text id="middle">Middle</text>
            </layout>
            <layout id="tall" height="100.0" main_justify="true">
                <button id="stretched">Stretched</button>
            </layout>
        </layout>"#,
    );
    let mut state = State::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let rect = |id: &str| v.response(id).unwrap().rect;
    assert!(
        rect("w4").top() >= rect("w1").bottom(),
        "main_wrap starts new rows: {:?} {:?} {:?}",
        rect("w1"),
        rect("w4"),
        rect("wrap")
    );
    assert!(
        (rect("wide").width() - 600.0).abs() < 0.5,
        "{:?}",
        rect("wide")
    );
    // Like egui's Button, a button paints the whole justified slot, not only its response.
    let painted = |r: egui::Rect| {
        out.shapes.iter().any(|c| {
            matches!(&c.shape, egui::Shape::Rect(shape) if (shape.rect.width() - r.width()).abs() < 0.5
                && (shape.rect.height() - r.height()).abs() < 0.5)
        })
    };
    assert!(painted(rect("wide")), "cross_justify stretches the button");
    assert!(
        (rect("stretched").height() - 100.0).abs() < 0.5 && painted(rect("stretched")),
        "main_justify stretches it along the main axis: {:?}",
        rect("stretched")
    );
    // A text keeps its size, and main_align places it in the justified slot.
    let middle = (out.shapes.iter())
        .find_map(|c| match &c.shape {
            egui::Shape::Text(t) if t.galley.text() == "Middle" => {
                Some(egui::Rect::from_min_size(t.pos, t.galley.size()))
            }
            _ => None,
        })
        .expect("the text is painted");
    let centered = rect("centered");
    assert!(
        (middle.center().y - centered.center().y).abs() < 1.0,
        "{middle:?} in {centered:?}"
    );
    assert!(v.last_error().is_none());
}

#[test]
fn layouts_disable_and_fade_their_subtree() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <layout :disabled="disabled"><button id="off" @click="increment">Off</button></layout>
            <button id="on" @click="increment">On</button>
        </layout>"#,
    );
    let mut state = State::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    click(&ctx, &mut v, &mut state, "off");
    assert_eq!(state.count, 0, "a disabled layout disables its children");
    click(&ctx, &mut v, &mut state, "on");
    assert_eq!(state.count, 1, "siblings stay enabled");
    state.enabled = true;
    // egui hit-tests against the previous pass's widgets, so let the enabled button register.
    frame(&ctx, &mut v, &mut state, vec![], false);
    click(&ctx, &mut v, &mut state, "off");
    assert_eq!(state.count, 2, ":disabled follows its binding");

    let shapes = |template: &str| {
        let mut v = view(template);
        let out = output(&ctx, &mut v, &mut State::default(), vec![]);
        // egui's painter turns every shape into a Noop at opacity 0.
        (out.shapes.iter())
            .filter(|c| !matches!(c.shape, egui::Shape::Noop))
            .count()
    };
    assert!(shapes(r#"<layout><button>B</button></layout>"#) > 0);
    assert_eq!(
        shapes(r#"<layout opacity="0.0"><button>B</button></layout>"#),
        0
    );
}

#[test]
fn layout_sizing_bindings_are_f32_and_clamped() {
    let ctx = light_ctx();
    let mut v = metrics_view(
        r#"<layout id="box" :min_height="width" :opacity="gap"><text>A</text></layout>"#,
    );
    let mut state = Metrics {
        width: 140.0,
        gap: 2.0,
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.response("box").unwrap().rect.height() >= 140.0);
    let error = v.last_error().expect("opacity 2.0 is out of range");
    assert!(
        error
            .message
            .contains("':opacity' is 2.0, but must be from 0.0 to 1.0"),
        "{error}"
    );
    assert!(
        metrics()
            .load(Source::inline(
                "bad.ecml",
                r#"<layout :min_height="pad" />"#
            ))
            .err()
            .unwrap()
            .message
            .contains("has type i8, but this attribute takes f32")
    );
}

#[test]
fn a_bound_height_spacer_centers_a_measured_group_from_rust() {
    // The host pattern from ecml_hello_world: Rust reads the group's height from the
    // previous show and binds the space above it; an empty layout with a height takes it.
    let ctx = light_ctx();
    let mut v = metrics_view(
        r#"<layout cross_align="center">
            <layout :height="width" />
            <layout id="page" max_width="200.0">
                <text>One</text>
                <text>Two</text>
                <text>Three</text>
            </layout>
        </layout>"#,
    );
    let mut state = Metrics::default();
    let mut passes = 0;
    for _ in 0..2 {
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(600.0, 500.0),
                )),
                ..Default::default()
            },
            |ui| {
                let available = ui.available_height();
                let page = v.response("page").map_or(0.0, |r| r.rect.height());
                let top = ((available - page) / 2.0 - ui.spacing().item_spacing.y).max(0.0);
                if top != state.width {
                    state.width = top;
                    ui.ctx().request_discard("center");
                }
                v.show(ui, &mut state);
            },
        );
        output.textures_delta.clear();
        passes += output.platform_output.num_completed_passes;
    }
    let page = v.response("page").unwrap().rect;
    assert!(page.height() > 40.0, "{page:?}");
    assert!((page.center().y - 250.0).abs() < 0.5, "{page:?}");
    // The 200-point box is centered horizontally; the response covers its content.
    assert!((page.left() - 200.0).abs() < 0.5, "{page:?}");
    // The first frame measures and redraws once; the second is already stable.
    assert_eq!(passes, 3);
    assert!(v.last_error().is_none());
}

#[test]
fn hello_world_centers_its_card_and_fits_its_window() {
    // ecml_hello_world's template and host code, at its window size.
    #[derive(Default)]
    struct Hello {
        name: String,
        count: i32,
        enabled: bool,
        dark: bool,
        top_space: f32,
    }
    let mut v = View::<Hello>::builder()
        .model("name", |s| s.name.clone(), |s, value| s.name = value)
        .model("enabled", |s| s.enabled, |s, value| s.enabled = value)
        .bind("count", |s| s.count)
        .bind("top_space", |s| s.top_space)
        .bind("can_increment", |s| s.enabled && s.count < 10)
        .bind("theme_label", |s| {
            if s.dark { "Light mode" } else { "Dark mode" }.to_owned()
        })
        .on("increment", |s| s.count += 1)
        .on("reset", |s| s.count = 0)
        .on("toggle_theme", |s| s.dark = !s.dark)
        .load(Source::inline(
            "counter.ecml",
            include_str!("../../examples/ecml_hello_world/counter.ecml"),
        ))
        .unwrap();
    let ctx = light_ctx();
    let mut state = Hello {
        enabled: true,
        ..Default::default()
    };
    let mut panel = egui::Rect::NOTHING;
    for size in [
        egui::vec2(480.0, 460.0),
        egui::vec2(480.0, 460.0),
        egui::vec2(480.0, 800.0),
    ] {
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
                ..Default::default()
            },
            |ui| {
                egui::CentralPanel::default().show(ui, |ui| {
                    panel = ui.available_rect_before_wrap();
                    let available = ui.available_height();
                    let card = v.response("page").map_or(0.0, |r| r.rect.height());
                    let gap = ui.spacing().item_spacing.y;
                    let top_space = ((available - card) / 2.0 - gap).max(0.0);
                    if top_space != state.top_space {
                        state.top_space = top_space;
                        ui.ctx().request_discard("center the ECML card");
                    }
                    v.show(ui, &mut state);
                });
            },
        );
        output.textures_delta.clear();
        let page = v.response("page").unwrap().rect;
        assert!(
            (page.center().y - panel.center().y).abs() < 1.0,
            "{size:?}: card {page:?} in panel {panel:?}"
        );
        let button = v.response("increment").unwrap().rect;
        assert!(
            panel.contains_rect(button),
            "button {button:?} outside {panel:?}"
        );
        let (toggle, input) = (v.response("enabled").unwrap(), v.response("name").unwrap());
        assert!(
            // The rows between them take about 120 points; a row that took the
            // remaining height would take hundreds.
            toggle.rect.top() - input.rect.bottom() < 160.0,
            "a row consumed the remaining window height"
        );
    }
    assert!(v.last_error().is_none());
}

#[derive(Default)]
struct Board {
    filter: String,
    ratio: f32,
    total: i32,
    dark: bool,
    removed: usize,
}
fn board_view(template: &str) -> Result<View<Board>, Error> {
    use crate::icon::ICONS;
    View::<Board>::builder()
        .model("filter", |s| s.filter.clone(), |s, v| s.filter = v)
        .model("dark", |s| s.dark, |s, v| s.dark = v)
        .bind("ratio", |s| s.ratio)
        .bind("total", |s| s.total)
        .bind("on", |_| ICONS.eye.clone())
        .bind("off", |_| ICONS.eye_slash.clone())
        .on("toggle", |s| s.dark = !s.dark)
        .on("remove", |s| s.removed += 1)
        .load(Source::inline("board.ecml", template))
}
fn access_nodes(output: &egui::FullOutput) -> Vec<egui::accesskit::Node> {
    output
        .platform_output
        .accesskit_update
        .clone()
        .expect("accesskit enabled")
        .nodes
        .into_iter()
        .map(|(_, node)| node)
        .collect()
}

#[test]
fn icon_buttons_take_icon_bindings_name_themselves_and_click() {
    use crate::icon::ICONS;
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = board_view(
        r#"<icon_button id="theme" size="sm" variant="outline" :icon="dark ? on : off"
                        :aria_label="dark ? 'Light mode' : 'Dark mode'" @click="toggle" />"#,
    )
    .unwrap();
    let mut state = Board::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let size = v.response("theme").unwrap().rect.size();
    assert_eq!(
        size,
        egui::vec2(theme().button.sm.min_height, theme().button.sm.min_height)
    );
    let named = access_nodes(&out)
        .iter()
        .any(|n| n.role() == Role::Button && n.label() == Some("Dark mode"));
    assert!(named, "aria_label names the icon button");
    assert!(ctx.try_load_bytes(ICONS.eye_slash.uri().unwrap()).is_ok());
    let pos = v.response("theme").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert!(state.dark);
    output(&ctx, &mut v, &mut state, vec![]);
    assert!(
        ctx.try_load_bytes(ICONS.eye.uri().unwrap()).is_ok(),
        "the condition picks on"
    );
    assert!(v.last_error().is_none());
}

#[test]
fn avatars_draw_the_first_letter_name_themselves_and_click_when_handled() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = board_view(
        r#"<layout main_dir="left_to_right">
            <avatar id="ann" name="ann {{ total }}" size="lg" />
            <avatar id="bob" :name="dark ? 'Bob' : 'Bea'" :image="none" fill="$theme.colors.primary.l3" @click="toggle" />
        </layout>"#,
    )
    .unwrap();
    let mut state = Board {
        total: 3,
        ..Default::default()
    };
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let lg = theme().avatar.lg.size;
    assert_eq!(v.response("ann").unwrap().rect.size(), egui::vec2(lg, lg));
    let md = theme().avatar.md.size;
    assert_eq!(v.response("bob").unwrap().rect.size(), egui::vec2(md, md));
    let shapes = text_shapes(&out);
    assert!(
        shapes.contains_key("A") && shapes.contains_key("B"),
        "{:?}",
        shapes.keys()
    );
    let nodes = access_nodes(&out);
    let named = |role: Role, name: &str| {
        nodes
            .iter()
            .any(|n| n.role() == role && n.label() == Some(name))
    };
    assert!(
        named(Role::Image, "ann 3"),
        "an avatar is an image named after the person"
    );
    assert!(
        named(Role::Button, "Bea"),
        "a button once @click handles it"
    );
    let pos = v.response("bob").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert!(state.dark);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(access_nodes(&out).iter().any(|n| n.label() == Some("Bob")));
    assert!(v.last_error().is_none());
}

#[test]
fn links_open_their_href_and_run_click_handlers() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = board_view(
        r#"<layout main_dir="left_to_right">
            <link id="docs" href="https://example.com/{{ total }}" open="new_tab">Docs</link>
            <link id="route" href="/settings" :open="dark ? 'same_tab' : 'none'" variant="ghost"
                  size="sm" color="$theme.colors.red" @click="toggle">Settings</link>
            <link id="icon" href="https://example.com" :icon_right="on" aria_label="Example site" />
        </layout>"#,
    )
    .unwrap();
    let mut state = Board {
        total: 3,
        ..Default::default()
    };
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let mut links: Vec<_> = access_nodes(&out)
        .iter()
        .filter(|n| n.role() == Role::Link)
        .filter_map(|n| n.label().map(str::to_owned))
        .collect();
    links.sort();
    assert_eq!(links, ["Docs", "Example site", "Settings"]);
    let sm = theme().button.sm.min_height;
    assert_eq!(
        v.response("route").unwrap().rect.height(),
        sm,
        "a ghost button, sm"
    );
    // Clicks the link `id`; returns the URLs opened.
    let click = |v: &mut View<Board>, state: &mut Board, id: &str| {
        let pos = v.response(id).unwrap().rect.center();
        let mut opened = vec![];
        for pressed in [true, false] {
            let event = Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            let out = output(&ctx, v, state, vec![Event::PointerMoved(pos), event]);
            for command in out.platform_output.commands {
                if let egui::OutputCommand::OpenUrl(url) = command {
                    opened.push(url);
                }
            }
        }
        opened
    };
    assert_eq!(
        click(&mut v, &mut state, "docs"),
        [egui::OpenUrl::new_tab("https://example.com/3")]
    );
    assert!(click(&mut v, &mut state, "route").is_empty(), "open none");
    assert!(state.dark, "@click runs");
    assert_eq!(
        click(&mut v, &mut state, "route"),
        [egui::OpenUrl::same_tab("/settings")]
    );
    assert!(!state.dark);
    assert!(v.last_error().is_none());
}

#[test]
fn tooltips_show_their_text_while_the_target_has_keyboard_focus() {
    let ctx = light_ctx();
    let mut v = board_view(
        r#"<layout main_dir="left_to_right">
            <tooltip text="Delete {{ total }}">
                <icon_button id="remove" :icon="on" aria_label="Delete a" @click="remove" />
            </tooltip>
            <tooltip text="Save it"><button id="save">Save</button></tooltip>
        </layout>"#,
    )
    .unwrap();
    let mut state = Board {
        total: 3,
        ..Default::default()
    };
    let shown = |out: &egui::FullOutput, text: &str| text_shapes(out).contains_key(text);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(!shown(&out, "Delete 3"), "hidden until hovered or focused");
    output(&ctx, &mut v, &mut state, vec![key(egui::Key::Tab)]);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(v.response("remove").unwrap().has_focus());
    assert!(
        shown(&out, "Delete 3"),
        "keyboard focus shows the interpolated tooltip"
    );
    assert!(!shown(&out, "Save it"));
    output(&ctx, &mut v, &mut state, vec![key(egui::Key::Tab)]);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(
        shown(&out, "Save it") && !shown(&out, "Delete 3"),
        "button tooltips too"
    );
}

#[test]
fn progress_fills_the_row_and_reads_its_name_and_value() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = board_view(
        r#"<layout>
            <progress id="done" :value="ratio" aria_label="Completed" />
            <progress id="busy" width="120.0" height="4.0" />
        </layout>"#,
    )
    .unwrap();
    let mut state = Board {
        ratio: 0.6,
        ..Default::default()
    };
    let out = output(&ctx, &mut v, &mut state, vec![]);
    // The 600 point wide screen, less the root Ui's margins.
    let done = v.response("done").unwrap().rect;
    assert!(done.width() > 560.0, "fills the row: {done:?}");
    assert_eq!(
        v.response("busy").unwrap().rect.size(),
        egui::vec2(120.0, 4.0)
    );
    let bar = access_nodes(&out)
        .into_iter()
        .find(|n| n.role() == Role::ProgressIndicator && n.label() == Some("Completed"))
        .expect("aria_label names the bar");
    assert_eq!(bar.numeric_value().map(f64::round), Some(60.0));
    // A bound value outside 0.0..=1.0 is clamped and reported.
    state.ratio = 1.5;
    output(&ctx, &mut v, &mut state, vec![]);
    let error = v.last_error().expect("out of range");
    assert!(error.message.contains("must be from 0.0 to 1.0"), "{error}");
}

#[test]
fn segmented_control_writes_the_chosen_value_to_a_string_model() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = board_view(
        r#"<segmented_control id="filter" e-model="filter">
            <choice value="all">All {{ total }}</choice>
            <choice value="active">Active</choice>
            <choice value="completed">Completed</choice>
        </segmented_control>"#,
    )
    .unwrap();
    let mut state = Board {
        filter: "all".into(),
        total: 5,
        ..Default::default()
    };
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let radios: Vec<_> = access_nodes(&out)
        .into_iter()
        .filter(|n| n.role() == Role::RadioButton)
        .map(|n| n.label().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(radios.len(), 3);
    assert!(
        radios.contains(&"All 5".to_owned()),
        "labels interpolate: {radios:?}"
    );
    let group = v.response("filter").unwrap().rect;
    click_at(
        &ctx,
        &mut v,
        &mut state,
        egui::pos2(group.right() - 4.0, group.center().y),
    );
    assert_eq!(state.filter, "completed");
    // A model matching no choice selects none, and is left alone until one is chosen.
    state.filter = "other".into();
    output(&ctx, &mut v, &mut state, vec![]);
    assert_eq!(state.filter, "other");
    assert!(v.last_error().is_none());
}

#[test]
fn segmented_control_choices_mix_icons_and_text() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    egui_extras::install_image_loaders(&ctx);
    let mut v = board_view(
        r#"<segmented_control id="view" e-model="filter" color="$theme.colors.red"
                animation="none" selected.font.weight="bold">
            <choice value="all" :icon="on">All</choice>
            <choice value="active" :icon="off" aria_label="Active only" />
            <choice value="completed">Done</choice>
        </segmented_control>"#,
    )
    .unwrap();
    let mut state = Board {
        filter: "all".into(),
        ..Default::default()
    };
    let mut out = output(&ctx, &mut v, &mut state, vec![]);
    for _ in 0..2 {
        out = output(&ctx, &mut v, &mut state, vec![]);
    }
    assert!(v.last_error().is_none(), "{:?}", v.last_error());
    let mut radios: Vec<_> = access_nodes(&out)
        .into_iter()
        .filter(|n| n.role() == Role::RadioButton)
        .collect();
    radios.sort_by(|a, b| {
        let x = |n: &egui::accesskit::Node| n.bounds().map_or(0.0, |b| b.x0);
        x(a).total_cmp(&x(b))
    });
    let names: Vec<_> = radios
        .iter()
        .map(|n| n.label().unwrap_or_default())
        .collect();
    assert_eq!(names, ["All", "Active only", "Done"]);
    // The icon-only choice is a square; the others are as wide as what they show.
    let size = |n: &egui::accesskit::Node| {
        let b = n.bounds().expect("choices have bounds");
        (b.x1 - b.x0, b.y1 - b.y0)
    };
    let (width, height) = size(&radios[1]);
    assert!((width - height).abs() < 0.5, "{width} x {height}");
    assert!(size(&radios[0]).0 > width);
}

#[test]
fn choice_icon_and_segmented_control_attribute_errors() {
    for (source, message) in [
        (
            r#"<segmented_control e-model="filter"><choice value="a" :icon="on" /></segmented_control>"#,
            "needs aria_label",
        ),
        (
            r#"<segmented_control e-model="filter"><choice value="a" aria_label="A">A</choice></segmented_control>"#,
            "named by its text",
        ),
        (
            r#"<segmented_control e-model="filter"><choice value="a" icon="on">A</choice></segmented_control>"#,
            "is not an icon",
        ),
        (
            r#"<select e-model="filter"><choice value="a" :icon="on">A</choice></select>"#,
            "takes no :icon",
        ),
        (
            r#"<segmented_control e-model="filter" animation="slow"><choice value="a">A</choice></segmented_control>"#,
            "must be one of",
        ),
        (
            r#"<button font.weight="heavy">Save</button>"#,
            "must be one of",
        ),
    ] {
        let error = board_view(source)
            .err()
            .unwrap_or_else(|| panic!("{source} loads"));
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 1, "{source}");
    }
    // The animation presets, and a font weight on buttons and badges, load.
    for source in [
        r#"<segmented_control e-model="filter" :animation="dark ? 'bouncy' : 'smooth'"><choice value="a">A</choice></segmented_control>"#,
        r#"<segmented_control e-model="filter" animation="snappy" unselected.font.weight="regular"><choice value="a">A</choice></segmented_control>"#,
        r#"<layout><button font.weight="semi_bold">Save</button><badge font.weight="bold">New</badge></layout>"#,
    ] {
        board_view(source).unwrap_or_else(|e| panic!("{source}: {e}"));
    }
}

#[test]
fn icons_take_style_fields_and_an_optional_name() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = board_view(
        r#"<layout>
            <icon id="big" :icon="on" box_size="48.0" icon_size="24.0"
                  color="$theme.colors.fg.subtle" aria_label="Nothing to do" />
            <icon id="plain" :icon="off" />
        </layout>"#,
    )
    .unwrap();
    let mut state = Board::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert_eq!(
        v.response("big").unwrap().rect.size(),
        egui::vec2(48.0, 48.0)
    );
    let md = theme().text_size.md;
    assert_eq!(v.response("plain").unwrap().rect.size(), egui::vec2(md, md));
    let images: Vec<_> = access_nodes(&out)
        .into_iter()
        .filter(|n| n.role() == Role::Image)
        .map(|n| n.label().map(str::to_owned))
        .collect();
    assert!(images.contains(&Some("Nothing to do".into())), "{images:?}");
}

#[test]
fn new_component_errors_have_source_locations() {
    for (source, message) in [
        ("<icon_button aria_label=\"x\" />", "needs :icon"),
        ("<icon_button :icon=\"on\" />", "needs aria_label"),
        (
            "<icon_button icon=\"on\" aria_label=\"x\" />",
            "is not an icon",
        ),
        (
            "<icon_button :icon=\"on\" aria_label=\"x\" disabled=\"true\" />",
            "unknown attribute",
        ),
        ("<link>Docs</link>", "needs href"),
        ("<link href=\"/a\" />", "needs aria_label"),
        (
            "<link href=\"/a\" open=\"blank\">A</link>",
            "must be one of",
        ),
        (
            "<link href=\"/a\" variant=\"big\">A</link>",
            "must be one of",
        ),
        (
            "<link href=\"/a\" disabled=\"true\">A</link>",
            "unknown attribute",
        ),
        ("<avatar />", "needs name"),
        ("<avatar name=\"a\" size=\"xl\" />", "must be one of"),
        ("<avatar name=\"a\" fill=\"red\" />", "is not a color"),
        ("<icon />", "needs :icon"),
        ("<icon :icon=\"on\" color=\"red\" />", "is not a color"),
        ("<progress value=\"1.5\" />", "must be from 0.0 to 1.0"),
        ("<progress :value=\"total\" />", "takes f32"),
        ("<button tooltip=\"x\">B</button>", "unknown attribute"),
        (
            "<tooltip><button>B</button></tooltip>",
            "<tooltip> needs text",
        ),
        (
            "<tooltip text=\"x\">B</tooltip>",
            "text content is only allowed",
        ),
        (
            "<tooltip text=\"x\"></tooltip>",
            "wraps exactly one element, such as <button>, but has 0",
        ),
        (
            "<tooltip text=\"x\"><button>A</button><button>B</button></tooltip>",
            "but has 2",
        ),
        (
            "<tooltip text=\"x\"><template><button>B</button></template></tooltip>",
            "cannot wrap <template>",
        ),
        (
            "<tooltip text=\"x\"><button e-if=\"busy\">B</button></tooltip>",
            "takes no e-if; put it on the <tooltip>",
        ),
        (
            "<segmented_control e-model=\"dark\"><choice value=\"a\">A</choice></segmented_control>",
            "takes String",
        ),
        (
            "<segmented_control e-model=\"filter\" />",
            "at least one <choice",
        ),
        (
            "<segmented_control e-model=\"filter\"><choice value=\"a\">A</choice><text /></segmented_control>",
            "holds only <choice> and <template>",
        ),
        (
            "<segmented_control e-model=\"filter\"><choice>A</choice></segmented_control>",
            "needs value",
        ),
        (
            "<segmented_control e-model=\"filter\"><choice value=\"a\" id=\"x\">A</choice></segmented_control>",
            "among choices takes no id",
        ),
        (
            "<segmented_control e-model=\"filter\"><choice value=\"a\" :visible=\"dark\">A</choice></segmented_control>",
            "among choices takes no :visible",
        ),
        (
            "<segmented_control e-model=\"filter\"><choice value=\"a\" size=\"sm\">A</choice></segmented_control>",
            "unknown attribute 'size'",
        ),
        (
            "<segmented_control e-model=\"filter\"><choice value=\"a\">A</choice><choice value=\"a\">B</choice></segmented_control>",
            "duplicate choice value",
        ),
        (
            "<layout><choice value=\"a\" /></layout>",
            "<choice> belongs in <segmented_control> or <select>",
        ),
    ] {
        let error = board_view(&format!("\n{source}")).err().expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
        assert_eq!(error.line, 2, "{source}");
    }
}

// ---- imports, props and slots ----

/// An inline root with other files its imports may name, by path from the root.
fn files<S: 'static>(builder: Builder<S>, files: &[(&str, &str)]) -> Result<View<S>, Error> {
    let (root, rest) = files.split_first().expect("a root file");
    let mut source = Source::inline(root.0, root.1);
    for (name, text) in rest {
        source = source.with_import(*name, *text);
    }
    builder.load(source)
}
const PANEL: &str = r#"define Props {
    title: String,
}
define Slots {
    default,
    footer,
}
<frame id="box" inner_margin="4">
    <layout>
        <text id="title">{{ title }}</text>
        <slot />
        <slot name="footer"><text id="fallback">No footer</text></slot>
    </layout>
</frame>"#;
const FIELD: &str = r#"<!-- A labelled text field. -->
import Panel from "../panel.ecml"
define Props {
    value: &mut String,
    label: String,
    locked: bool = false
}
<layout main_dir="left_to_right">
    <text id="label">{{ label }}</text>
    <text_edit id="input" e-model="value" :disabled="locked" width="120.0" />
</layout>"#;

#[test]
fn components_take_props_and_fill_slots_from_the_caller() {
    let ctx = light_ctx();
    let mut view = files(
        builder(),
        &[
            (
                "ui/root.ecml",
                r#"import Panel from "./panel.ecml"
import Field from "./parts/field.ecml"

<layout>
    <Panel id="panel" title="Settings {{ count }}">
        <Field id="field" :value="name" label="Name" :locked="disabled" />
        <template #footer>
            <button id="inc" @click="increment">Inc</button>
        </template>
    </Panel>
    <Panel id="plain" :title="'Plain'" />
</layout>"#,
            ),
            ("ui/panel.ecml", PANEL),
            ("ui/parts/field.ecml", FIELD),
        ],
    )
    .unwrap();
    let mut state = State {
        enabled: true,
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    // The instance's id names the component's root; ids inside it are prefixed by it.
    assert!(view.response("panel").is_some());
    assert!(view.response("panel.title").is_some());
    assert!(view.response("plain.title").is_some());
    // Slot content belongs to the caller: its ids are the caller's.
    assert!(view.response("inc").is_some());
    assert!(view.response("field.input").is_some());
    // A slot the caller does not fill draws its fallback.
    assert!(view.response("panel.fallback").is_none());
    assert!(view.response("plain.fallback").is_some());
    click(&ctx, &mut view, &mut state, "inc");
    assert_eq!(state.count, 1);
    // A &mut prop writes through to the caller's model.
    view.response("field.input").unwrap().request_focus();
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::Text("Ann".into())],
        true,
    );
    assert_eq!(state.name, "Ann");
    // A bool prop takes the caller's condition.
    state.enabled = false;
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(!view.response("field.input").unwrap().enabled());
}

#[test]
fn component_errors_name_the_file_and_where_it_is_used() {
    let root = |body: &str| {
        format!(
            "import Field from \"./field.ecml\"\nimport Panel from \"./panel.ecml\"\n<layout>\n{body}\n</layout>"
        )
    };
    let cases: Vec<(String, &str, &str)> = vec![
        (
            root("<Field :value=\"name\" />"),
            FIELD,
            "needs prop 'label'",
        ),
        (
            root("<Field :value=\"count\" label=\"x\" />"),
            FIELD,
            "has type i32",
        ),
        (
            root("<Field value=\"name\" label=\"x\" />"),
            FIELD,
            "pass a writable binding",
        ),
        (
            root("<Field :value=\"name\" label=\"x\" size=\"2\" />"),
            FIELD,
            "has no prop 'size'",
        ),
        (
            root("<Field :value=\"name\" label=\"x\" @click=\"increment\" />"),
            FIELD,
            "has no events",
        ),
        (
            root("<Field :value=\"name\" label=\"x\"><text /></Field>"),
            FIELD,
            "takes no content",
        ),
        (
            root("<Panel title=\"t\"><template #side><text /></template></Panel>"),
            FIELD,
            "has no slot 'side'",
        ),
        (
            root("<Panel title=\"t\"><text #footer /></Panel>"),
            FIELD,
            "belongs on a <template>",
        ),
        (
            root("<Panel title=\"t\"><text /><template #default><text /></template></Panel>"),
            FIELD,
            "other content cannot fill it",
        ),
        (root("<fragment />"), FIELD, "unknown component 'fragment'"),
        (root("<slot />"), FIELD, "belongs in imported files"),
        (
            root("<Field :value=\"name\" label=\"x\" />"),
            "define Props { value: &mut String, label: String, }\n<text_edit e-model=\"label\" />",
            "declare it as label: &mut String",
        ),
        (
            root("<Field :value=\"name\" label=\"x\" />"),
            "define Props { value: &mut String, label: String, }\n<layout :width=\"label\" />",
            "has type String",
        ),
        (
            root("<Field :value=\"name\" label=\"x\" />"),
            "define Props { value: &mut String, label: String, }\n<text>{{ missing }}</text>",
            "unknown binding 'missing' (in <Field> at root.ecml:4:1)",
        ),
        (
            root("<text />"),
            "define Props { value: Strin, }\n<text />",
            "unknown type 'Strin'",
        ),
        (
            root("<text />"),
            "define Props { value: &mut String = \"x\", }\n<text />",
            "takes no default",
        ),
        (
            root("<text />"),
            "define Props { on: bool = yes, }\n<text />",
            "write true or false",
        ),
        // An imported file is checked even when nothing draws it.
        (
            root("<text />"),
            "<text>{{ missing }}</text>",
            "unknown binding 'missing'",
        ),
        (
            root("<text />"),
            "define Slots { default, }\n<layout><slot /><slot /></layout>",
            "drawn twice",
        ),
        (
            root("<text />"),
            "define Slots { default, }\n<layout><slot name=\"footer\" /></layout>",
            "not declared",
        ),
    ];
    let plain = FIELD.replace("import Panel from \"../panel.ecml\"\n", "");
    for (root_text, field, message) in cases {
        let field = if field == FIELD {
            plain.as_str()
        } else {
            field
        };
        let error = files(
            builder(),
            &[
                ("root.ecml", &root_text),
                ("field.ecml", field),
                ("panel.ecml", PANEL),
            ],
        )
        .err()
        .unwrap_or_else(|| panic!("{root_text} / {field} loads"));
        assert!(
            error.message.contains(message),
            "{root_text} / {field}: {error}"
        );
    }
    // Errors inside a component are located in its own file.
    let error = files(
        builder(),
        &[
            ("root.ecml", &root("<Field :value=\"name\" label=\"x\" />")),
            (
                "field.ecml",
                "define Props { value: &mut String, label: String, }\n\n<text>{{ missing }}</text>",
            ),
            ("panel.ecml", PANEL),
        ],
    )
    .err()
    .unwrap();
    assert_eq!((error.file.as_str(), error.line), ("field.ecml", 3));
}

#[test]
fn imports_may_cycle_but_drawing_may_not_recurse() {
    let a = "import B from \"./b.ecml\"\n<layout><B /></layout>";
    // b imports a without drawing it: allowed, as in TypeScript.
    let b = "import A from \"./a.ecml\"\n<text>b</text>";
    assert!(files(builder(), &[("a.ecml", a), ("b.ecml", b)]).is_ok());
    let b = "import A from \"./a.ecml\"\n<layout><A /></layout>";
    let error = files(builder(), &[("a.ecml", a), ("b.ecml", b)])
        .err()
        .unwrap();
    assert!(
        error
            .message
            .contains("draws itself: a.ecml → b.ecml → a.ecml"),
        "{error}"
    );
    // A component may not be drawn inside itself through a slot of its own content
    // either, but the same component may be nested by the caller.
    let panel = files(
        builder(),
        &[
            (
                "root.ecml",
                "import Panel from \"./panel.ecml\"\n<Panel title=\"a\"><Panel title=\"b\" /></Panel>",
            ),
            ("panel.ecml", PANEL),
        ],
    );
    assert!(panel.is_ok(), "{:?}", panel.err());
}

#[test]
fn file_prologues_are_strict() {
    for (source, message) in [
        ("import A from \"a.ecml\"\n<text />", "start with ./"),
        (
            "import A from \"./a.ecml\";\n<text />",
            "one import per line",
        ),
        ("import button from \"./a.ecml\"\n<text />", "built-in tag"),
        (
            "import A from \"./a.ecml\"\nimport A from \"./a.ecml\"\n<text />",
            "imported twice",
        ),
        (
            "import A from \"./missing.ecml\"\n<text />",
            "cannot read './missing.ecml'",
        ),
        (
            "define Props { a: bool, }\n<text />",
            "define Props belongs in imported files",
        ),
        ("define Things { }\n<text />", "unknown definition"),
        (
            "hello <text />",
            "expected import, define or the root element",
        ),
    ] {
        let error = files(builder(), &[("root.ecml", source), ("a.ecml", "<text />")])
            .err()
            .unwrap_or_else(|| panic!("{source} loads"));
        assert!(error.message.contains(message), "{source}: {error}");
    }
    for props in [
        "define Props { a: bool = true }",
        "define Props { a: bool = true, }",
        "define Props {\n    a: String = 'x',\n    <!-- a comment -->\n    b: f32 = 8.0,\n}",
        "define Props {}",
    ] {
        let component = format!("{props}\n<text />");
        files(
            builder(),
            &[
                ("root.ecml", "import A from \"./a.ecml\"\n<A />"),
                ("a.ecml", &component),
            ],
        )
        .unwrap_or_else(|e| panic!("{props}: {e}"));
    }
    for (props, message) in [
        ("define Props { a bool }", "expected ':'"),
        ("define Props { a: bool b: f32 }", "expected ',' or '}'"),
        ("define Props { a: Row }", "expected Row<list>"),
        ("define Props { a: fn(x) }", "write fn()"),
        ("define Props { a: bool, a: f32 }", "defined twice"),
    ] {
        let component = format!("{props}\n<text />");
        let error = files(
            builder(),
            &[
                ("root.ecml", "import A from \"./a.ecml\"\n<text />"),
                ("a.ecml", &component),
            ],
        )
        .err()
        .unwrap_or_else(|| panic!("{props} loads"));
        assert!(error.message.contains(message), "{props}: {error}");
    }
}

#[test]
fn row_and_list_props_alias_the_callers_rows() {
    let ctx = light_ctx();
    let mut view = files(
        todos(),
        &[
            (
                "todos.ecml",
                r#"import Row from "./row.ecml"
import Titles from "./titles.ecml"
<layout>
    <Row e-for="todo in todos" id="row" :todo="todo" :on_remove="todo.remove" />
    <Titles id="titles" :items="todos" />
</layout>"#,
            ),
            (
                "row.ecml",
                r#"define Props {
    todo: Row<todos>,
    on_remove: fn(),
}
<layout id="line" main_dir="left_to_right">
    <checkbox id="done" e-model="todo.done" />
    <text :strikethrough="$contains_pointer.line">{{ todo.title }}</text>
    <button id="remove" @click="on_remove">Remove</button>
</layout>"#,
            ),
            (
                "titles.ecml",
                r#"define Props {
    items: List<todos>,
}
<layout>
    <text e-for="t in items" id="title">{{ t.title }}</text>
</layout>"#,
            ),
        ],
    )
    .unwrap();
    let mut state = Todos {
        todos: vec![todo(1, "a"), todo(2, "b")],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.row_response("row.title", &1).is_none());
    assert!(view.row_response("titles.title", &2).is_some());
    row_click(&ctx, &mut view, &mut state, "row.done", 1);
    assert!(state.todos[0].done);
    row_click(&ctx, &mut view, &mut state, "row.remove", 2);
    assert_eq!(state.removed, [2]);
    // Loop aliases stay in the file that writes the loop.
    let error = files(
        todos(),
        &[
            (
                "todos.ecml",
                "import Row from \"./row.ecml\"\n<layout><Row e-for=\"todo in todos\" /></layout>",
            ),
            ("row.ecml", "<text>{{ todo.title }}</text>"),
        ],
    )
    .err()
    .unwrap();
    assert!(
        error.message.contains("'todo' is not a loop alias"),
        "{error}"
    );
}

#[test]
fn the_watcher_reloads_when_an_imported_file_changes() {
    use std::{fs, time::Duration};
    let dir = std::env::temp_dir().join(format!("ecml-imports-{}", std::process::id()));
    fs::create_dir_all(dir.join("parts")).unwrap();
    let root = dir.join("root.ecml");
    fs::write(
        &root,
        "import Part from \"./parts/part.ecml\"\n<layout><Part id=\"part\" /></layout>",
    )
    .unwrap();
    fs::write(dir.join("parts/part.ecml"), "<text id=\"old\">old</text>").unwrap();
    let mut view = builder().load(Source::file(&root)).unwrap();
    let ctx = light_ctx();
    let mut state = State::default();
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(view.response("part").is_some());
    fs::write(
        dir.join("parts/part.ecml"),
        "import Other from \"./other.ecml\"\n<layout id=\"new\"><Other id=\"other\" /></layout>",
    )
    .unwrap();
    fs::write(dir.join("parts/other.ecml"), "<text id=\"inner\">x</text>").unwrap();
    let mut found = false;
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(50));
        frame(&ctx, &mut view, &mut state, vec![], false);
        if view.response("part.other").is_some() {
            found = true;
            break;
        }
    }
    assert!(found, "{:?}", view.last_error());
    // The file imported only after the first load is watched too.
    fs::write(
        dir.join("parts/other.ecml"),
        "<text id=\"changed\">y</text>",
    )
    .unwrap();
    let mut found = false;
    for _ in 0..40 {
        std::thread::sleep(Duration::from_millis(50));
        frame(&ctx, &mut view, &mut state, vec![], false);
        if view.response("part.other").is_some() && view.last_error().is_none() {
            found = true;
            break;
        }
    }
    assert!(found);
    drop(view);
    fs::remove_dir_all(dir).unwrap();
}

#[derive(Default)]
struct Maybe {
    busy: bool,
    label: Option<String>,
    ratio: Option<f32>,
    icon: Option<egui::ImageSource<'static>>,
    flag: Option<bool>,
}
fn maybe_view(template: &str) -> Result<View<Maybe>, Error> {
    View::<Maybe>::builder()
        .bind("busy", |s| s.busy)
        .bind("label", |s| s.label.clone())
        .bind("ratio", |s| s.ratio)
        .bind("icon", |s| s.icon.clone())
        .bind("flag", |s| s.flag)
        .load(Source::inline("maybe.ecml", template))
}

#[test]
fn none_and_option_bindings_leave_optional_attributes_unset() {
    use crate::icon::ICONS;
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = View::<Maybe>::builder()
        .bind("busy", |s| s.busy)
        .bind("label", |s| s.label.clone())
        .bind("ratio", |s| s.ratio)
        .bind("icon", |s| s.icon.clone())
        .model("on", |s| s.busy, |s, v| s.busy = v)
        .load(Source::inline(
            "maybe.ecml",
            r#"<layout>
                <button id="sized" :width="busy ? none : 120.0" :aria_label="label">Save</button>
                <button id="iconed" :icon_left="icon">Go</button>
                <button id="plain">Go</button>
                <progress id="bar" :value="ratio" aria_label="Upload" />
                <checkbox e-model="on" aria_label="none" />
            </layout>"#,
        ))
        .unwrap();
    let mut state = Maybe::default();
    let label_of = |out: &egui::FullOutput, role: Role| -> Vec<String> {
        access_nodes(out)
            .into_iter()
            .filter(|n| n.role() == role)
            .filter_map(|n| n.label().map(str::to_owned))
            .collect()
    };
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert_eq!(v.response("sized").unwrap().rect.width(), 120.0);
    assert!(label_of(&out, Role::Button).contains(&"Save".to_owned()));
    let width = |v: &View<Maybe>, id: &str| v.response(id).unwrap().rect.width();
    assert_eq!(
        width(&v, "iconed"),
        width(&v, "plain"),
        "a None icon draws none"
    );
    let bar = access_nodes(&out)
        .into_iter()
        .find(|n| n.role() == Role::ProgressIndicator)
        .unwrap();
    assert_eq!(bar.numeric_value(), None, "a None value is indeterminate");
    assert!(
        label_of(&out, Role::CheckBox).contains(&"none".to_owned()),
        "static none is text"
    );

    state.busy = true;
    state.label = Some("Saving".into());
    state.ratio = Some(0.5);
    state.icon = Some(ICONS.eye.clone());
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert_ne!(
        width(&v, "sized"),
        120.0,
        "none leaves the width to the content"
    );
    assert!(label_of(&out, Role::Button).contains(&"Saving".to_owned()));
    assert!(
        width(&v, "iconed") > width(&v, "plain"),
        "Some icon is drawn"
    );
    let bar = access_nodes(&out)
        .into_iter()
        .find(|n| n.role() == Role::ProgressIndicator)
        .unwrap();
    assert_eq!(bar.numeric_value().map(f64::round), Some(50.0));
    assert!(v.last_error().is_none());
}

#[test]
fn required_targets_reject_none_and_option_bindings() {
    let fails = |template: &str, expected: &str| {
        let error = maybe_view(template).err().expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    };
    let option = "only optional attributes accept";
    fails(
        r#"<layout :width="busy ? none : 8.0" />"#,
        "this one is required",
    );
    fails(r#"<separator :ratio="ratio" />"#, option);
    fails(r#"<text>{{ label }}</text>"#, option);
    fails(
        r#"<text e-if="flag">x</text>"#,
        "compare it, as in flag == true",
    );
    fails(
        r#"<button :disabled="flag">x</button>"#,
        "compare it, as in flag == true",
    );
    fails(r#"<icon :icon="icon" />"#, option);
    fails(
        r#"<button :icon_left="icon" :aria_label="busy ? none : 'Go'" />"#,
        "this one is required",
    );
    let error = View::<Maybe>::builder()
        .model("label", |s| s.label.clone(), |s, v| s.label = v)
        .load(Source::inline("x", r#"<text_edit e-model="label" />"#))
        .err()
        .expect("an Option model");
    assert!(
        error.message.contains("only select's e-model accepts"),
        "{error}"
    );
}

#[derive(Default)]
struct Gadgets {
    volume: f32,
    limit: f32,
    title: Option<String>,
    busy: bool,
    clicks: usize,
    double_clicks: usize,
    menus: usize,
    open: bool,
    items: Vec<(u32, String)>,
    /// What widgets saw while drawing: (tag, enabled, max, title).
    seen: std::cell::RefCell<Vec<String>>,
}
fn gadgets() -> Builder<Gadgets> {
    View::<Gadgets>::builder()
        .bind("limit", |s| s.limit)
        .bind("title", |s| s.title.clone())
        .bind("busy", |s| s.busy)
        .model("open", |s| s.open, |s, v| s.open = v)
        .on("clicked", |s| s.clicks += 1)
        .on("double_clicked", |s| s.double_clicks += 1)
        .on("menu", |s| s.menus += 1)
        .widget("meter", |w| {
            w.prop::<f32>("max")
                .prop::<Option<String>>("title")
                .show(|ui, cx| {
                    let max = cx.prop::<f32>("max");
                    let title = cx.prop::<Option<String>>("title");
                    cx.state()
                        .seen
                        .borrow_mut()
                        .push(format!("meter {} {max} {title:?}", ui.is_enabled()));
                    let (rect, response) =
                        ui.allocate_exact_size(egui::vec2(80.0, 20.0), egui::Sense::click());
                    ui.painter().rect_filled(rect, 0.0, egui::Color32::GRAY);
                    response
                })
        })
        .widget("volume", |w| {
            w.show(|ui, cx| {
                let mut volume = cx.state().volume;
                let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0));
                if response.changed() {
                    cx.update(move |s| s.volume = volume);
                }
                response
            })
        })
        .widget("bump", |w| {
            w.show(|ui, cx| {
                let response = ui.button("Bump");
                cx.update(|s| s.volume += 1.0);
                response
            })
        })
        .widget("panel", |w| {
            w.slots(["default", "header"]).show(|ui, cx| {
                ui.vertical(|ui| {
                    cx.slot("header", ui);
                    cx.slot("default", ui);
                })
                .response
            })
        })
        .list(
            "items",
            |s| Box::new(s.items.iter()),
            |s, id| s.items.iter_mut().find(|i| i.0 == *id),
            |i| i.0,
            |row| {
                row.widget("badge", |w| {
                    w.show(|ui, cx| {
                        let seen = format!("badge {} {}", cx.key(), cx.row().1);
                        cx.state().seen.borrow_mut().push(seen);
                        ui.label(&cx.row().1)
                    })
                })
            },
        )
}
fn gadget_view(template: &str) -> Result<View<Gadgets>, Error> {
    gadgets().load(Source::inline("gadgets.ecml", template))
}
fn seen(state: &Gadgets) -> Vec<String> {
    state.seen.borrow_mut().drain(..).collect()
}

#[test]
fn rust_widgets_read_props_and_fire_events_from_their_response() {
    let ctx = light_ctx();
    let mut v = gadget_view(
        r#"<layout>
            <tooltip text="Meter">
                <x-meter id="a" :max="limit" title="Sales"
                         @click="clicked" @double_click="double_clicked" @secondary_click="menu" />
            </tooltip>
            <x-meter id="b" max="2.5" :title="busy ? none : title" :disabled="busy" />
        </layout>"#,
    )
    .unwrap();
    let mut state = Gadgets {
        limit: 9.0,
        title: Some("Bound".into()),
        ..Default::default()
    };
    output(&ctx, &mut v, &mut state, vec![]);
    assert_eq!(
        seen(&state),
        [
            "meter true 9 Some(\"Sales\")",
            "meter true 2.5 Some(\"Bound\")"
        ]
    );
    assert_eq!(v.response("a").unwrap().rect.size(), egui::vec2(80.0, 20.0));
    state.busy = true;
    output(&ctx, &mut v, &mut state, vec![]);
    assert_eq!(seen(&state)[1], "meter false 2.5 None", "disabled and none");

    let pos = v.response("a").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert_eq!(state.clicks, 1, "one click despite two passes");
    click_at(&ctx, &mut v, &mut state, pos);
    assert_eq!((state.clicks, state.double_clicks), (2, 1));
    for pressed in [true, false] {
        output(
            &ctx,
            &mut v,
            &mut state,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Secondary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
    assert_eq!((state.clicks, state.menus), (2, 1));
    // The tooltip shows while the widget has keyboard focus.
    let ctx = light_ctx();
    output(&ctx, &mut v, &mut state, vec![key(egui::Key::Tab)]);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(v.response("a").unwrap().has_focus());
    assert!(text_shapes(&out).contains_key("Meter"), "the tooltip shows");
    assert!(v.last_error().is_none());
}

#[test]
fn rust_widget_updates_run_once_after_the_traversal() {
    let ctx = light_ctx();
    let mut v = gadget_view(r#"<x-bump />"#).unwrap();
    let mut state = Gadgets::default();
    frame(&ctx, &mut v, &mut state, vec![], true);
    assert_eq!(state.volume, 1.0, "two passes, one update");
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.volume, 2.0);
}

#[test]
fn rust_widget_slots_draw_caller_content_in_the_callers_scope() {
    let ctx = light_ctx();
    let mut v = gadget_view(
        r#"<x-panel id="outer">
            <template #header><text>Header</text></template>
            <checkbox id="open" e-model="open" aria_label="Open" />
            <x-panel id="inner"><text>Nested</text></x-panel>
        </x-panel>"#,
    )
    .unwrap();
    let mut state = Gadgets::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let texts = text_shapes(&out);
    assert!(texts.contains_key("Header") && texts.contains_key("Nested"));
    let header = v.response("outer").unwrap().rect;
    assert!(header.height() > 20.0, "the panel holds its content");
    let pos = v.response("open").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert!(state.open, "e-model works inside a widget slot");
    assert!(v.last_error().is_none());
}

#[test]
fn row_widgets_receive_their_row_and_key() {
    let ctx = light_ctx();
    let mut v =
        gadget_view(r#"<layout><layout e-for="item in items"><x-item.badge /></layout></layout>"#)
            .unwrap();
    let mut state = Gadgets {
        items: vec![(1, "one".into()), (2, "two".into())],
        ..Default::default()
    };
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert_eq!(seen(&state), ["badge 1 one", "badge 2 two"]);
    assert!(text_shapes(&out).contains_key("two"));
}

#[test]
fn rust_widget_tags_are_checked_against_their_declaration() {
    let fails = |template: &str, expected: &str| {
        let error = gadget_view(template).err().expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    };
    fails("<x-gauge />", "unknown Rust widget 'gauge'");
    fails("<x-meter />", "needs prop 'max' (f32)");
    fails(r#"<x-meter max="1" />"#, "is an integer");
    fails(
        r#"<x-meter max="1.0" size="2" />"#,
        "its props are max, title",
    );
    fails(
        r#"<x-meter :max="busy ? none : 1.0" />"#,
        "this one is required",
    );
    fails(r#"<x-meter :max="title" />"#, "has type String");
    fails(
        r#"<x-meter max="1.0"><text>x</text></x-meter>"#,
        "declares no slots",
    );
    fails(
        r#"<x-panel><template #footer><text>x</text></template></x-panel>"#,
        "no slot 'footer'; its slots are default, header",
    );
    fails("<x-item.badge />", "not a loop alias");
    fails(
        r#"<layout><layout e-for="item in items"><x-item.meter /></layout></layout>"#,
        "unknown row widget 'meter'",
    );
    fails(
        r#"<x-volume e-model="open" />"#,
        "unknown attribute 'e-model'",
    );
    let import = View::<Gadgets>::builder()
        .load(
            Source::inline(
                "root.ecml",
                "import x-thing from \"./thing.ecml\"\n<x-thing />",
            )
            .with_import("thing.ecml", "<text />"),
        )
        .err()
        .expect("an x- import");
    assert!(import.message.contains("marks Rust widgets"), "{import}");
    let registration = |builder: Builder<Gadgets>, expected: &str| {
        let error = builder
            .load(Source::inline("x", "<text/>"))
            .err()
            .expect(expected);
        assert!(error.message.contains(expected), "{error}");
    };
    registration(
        gadgets().widget("meter", |w| w.show(|ui, _| ui.label("x"))),
        "duplicate widget 'meter'",
    );
    registration(
        View::builder().widget("w", |w| {
            w.prop::<bool>("disabled").show(|ui, _| ui.label("x"))
        }),
        "invalid prop name 'disabled'",
    );
    registration(
        View::builder().widget("w", |w| w.slots(["a", "a"]).show(|ui, _| ui.label("x"))),
        "duplicate slot 'a'",
    );
}

#[test]
#[should_panic(expected = "declares prop 'max' as f32, but it is used as i32")]
fn reading_a_prop_with_another_type_panics() {
    let ctx = light_ctx();
    let mut v = View::<Gadgets>::builder()
        .widget("w", |w| {
            w.prop::<f32>("max").show(|ui, cx| {
                cx.prop::<i32>("max");
                ui.label("x")
            })
        })
        .load(Source::inline("x", r#"<x-w max="1.0" />"#))
        .unwrap();
    output(&ctx, &mut v, &mut Gadgets::default(), vec![]);
}

#[test]
#[should_panic(expected = "draws slot 'default' twice")]
fn drawing_a_slot_twice_panics() {
    let ctx = light_ctx();
    let mut v = View::<Gadgets>::builder()
        .widget("w", |w| {
            w.slots(["default"]).show(|ui, cx| {
                cx.slot("default", ui);
                cx.slot("default", ui)
            })
        })
        .load(Source::inline("x", r#"<x-w><text>x</text></x-w>"#))
        .unwrap();
    output(&ctx, &mut v, &mut Gadgets::default(), vec![]);
}

#[test]
fn bool_attributes_may_be_written_without_a_value() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <button id="off" disabled @click="increment">Off</button>
            <button id="on" @click="increment">On</button>
            <text strikethrough>Struck</text>
        </layout>"#,
    );
    let mut state = State::default();
    let shown = drawn(&mut v, &mut state);
    assert_ne!(shown["Struck"].strikethrough, egui::Stroke::NONE);
    frame(&ctx, &mut v, &mut state, vec![], false);
    click(&ctx, &mut v, &mut state, "off");
    assert_eq!(state.count, 0, "disabled alone means disabled=\"true\"");
    click(&ctx, &mut v, &mut state, "on");
    assert_eq!(state.count, 1);

    // Components and widgets take it on bool props.
    let mut v = View::<Gadgets>::builder()
        .widget("w", |w| {
            w.prop::<bool>("flag")
                .prop::<Option<bool>>("maybe")
                .show(|ui, cx| {
                    let seen = format!("{} {:?}", cx.prop::<bool>("flag"), cx.prop::<Option<bool>>("maybe"));
                    cx.state().seen.borrow_mut().push(seen);
                    ui.label("w")
                })
        })
        .load(
            Source::inline(
                "root.ecml",
                "import Tag from \"./tag.ecml\"\n<layout><x-w flag maybe /><x-w flag=\"false\" /><Tag strong /></layout>",
            )
            .with_import(
                "tag.ecml",
                "define Props { strong: bool = false }\n<text :underline=\"strong\">Tag</text>",
            ),
        )
        .unwrap();
    let mut state = Gadgets::default();
    output(&ctx, &mut v, &mut state, vec![]);
    assert_eq!(seen(&state), ["true Some(true)", "false None"]);
    assert!(v.last_error().is_none());
}

#[test]
fn only_bool_attributes_take_the_shorthand() {
    let fails = |template: &str, expected: &str| {
        let error = builder()
            .load(Source::inline("x.ecml", template))
            .err()
            .expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    };
    let needs = "needs a value; only bool attributes";
    fails(r#"<text_edit e-model="name" hint_text />"#, needs);
    fails(r#"<layout width />"#, needs);
    fails(r#"<button variant>x</button>"#, needs);
    fails(
        r#"<segmented_control e-model="name"><choice value>A</choice></segmented_control>"#,
        needs,
    );
    fails(r#"<text :underline>x</text>"#, ":underline needs a value");
    fails(r#"<button @click>x</button>"#, "@click needs a value");
    fails(r#"<text e-if>x</text>"#, "e-if needs a value");
    fails(r#"<text id>x</text>"#, "id needs a value");
    let error = View::<Gadgets>::builder()
        .widget("w", |w| w.prop::<f32>("max").show(|ui, _| ui.label("x")))
        .load(Source::inline("x.ecml", "<x-w max />"))
        .err()
        .unwrap();
    assert!(error.message.contains(needs), "{error}");
    let error = View::<State>::builder()
        .load(
            Source::inline("root.ecml", "import Tag from \"./tag.ecml\"\n<Tag label />")
                .with_import(
                    "tag.ecml",
                    "define Props { label: String }\n<text>{{ label }}</text>",
                ),
        )
        .err()
        .unwrap();
    assert!(error.message.contains(needs), "{error}");
}

#[test]
fn scroll_areas_clip_their_content_and_keep_the_position_with_the_element() {
    let items: String = (0..30).map(|i| format!("<text>Item {i}</text>")).collect();
    let template = |above: &str| {
        format!(
            r#"<layout>{above}
                <scroll_area id="list" max_height="100.0">{items}</scroll_area>
                <scroll_area id="framed" framed :max_height="none" inner_frame.inner_margin.left="12">
                    <text>Framed</text>
                </scroll_area>
            </layout>"#
        )
    };
    let ctx = light_ctx();
    let mut v = builder()
        .load(Source::inline("scroll.ecml", template("")))
        .unwrap();
    let mut state = State::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let list = v.response("list").unwrap().rect;
    assert!((list.height() - 100.0).abs() < 1.0, "{list:?}");
    let framed = v.response("framed").unwrap().rect;
    let left = |out: &egui::FullOutput| {
        out.shapes
            .iter()
            .find_map(|c| match &c.shape {
                egui::Shape::Text(t) if t.galley.text() == "Framed" => Some(t.pos.x),
                _ => None,
            })
            .unwrap()
    };
    assert!(
        left(&out) - framed.left() >= 16.0,
        "frame margin and inner_frame.inner_margin.left inset the content"
    );

    // Where "Item 0" is, relative to the list, computed from any visible item: scrolled
    // out items are not painted.
    let items_at = |out: &egui::FullOutput| -> Vec<(usize, f32)> {
        out.shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => t
                    .galley
                    .text()
                    .strip_prefix("Item ")
                    .and_then(|i| i.parse().ok())
                    .map(|i| (i, t.pos.y)),
                _ => None,
            })
            .collect()
    };
    let first = items_at(&out);
    let row = first[1].1 - first[0].1;
    let item_offset = |out: &egui::FullOutput, v: &View<State>| {
        let top = v.response("list").unwrap().rect.top();
        let (i, y) = items_at(out)[0];
        y - i as f32 * row - top
    };
    let before = item_offset(&out, &v);
    let pos = list.center();
    output(
        &ctx,
        &mut v,
        &mut state,
        vec![
            Event::PointerMoved(pos),
            Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -200.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: Default::default(),
            },
        ],
    );
    let mut out = output(&ctx, &mut v, &mut state, vec![]);
    for _ in 0..60 {
        out = output(&ctx, &mut v, &mut state, vec![]);
    }
    let scrolled = item_offset(&out, &v);
    assert!(scrolled < before - 50.0, "{before} -> {scrolled}");

    // A structural change keeps the position: the explicit id names the same element.
    v.replace(template("<text>Above</text>"));
    output(&ctx, &mut v, &mut state, vec![]);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(text_shapes(&out).contains_key("Above"));
    assert!((item_offset(&out, &v) - scrolled).abs() < 1.0);
    assert!(v.last_error().is_none());
}

#[test]
fn scroll_area_attributes_are_checked() {
    let fails = |template: &str, expected: &str| {
        let error = builder()
            .load(Source::inline("x.ecml", template))
            .err()
            .expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    };
    fails(
        r#"<scroll_area scroll_axes="diagonal" />"#,
        "'scroll_axes' must be one of vertical, horizontal, both",
    );
    fails(
        r#"<scroll_area :framed="enabled" />"#,
        "unknown attribute ':framed'",
    );
    fails(r#"<scroll_area max_height="10" />"#, "is an integer");
    fails(
        r#"<scroll_area inner_frame.inner_margin="4.0" />"#,
        "is a float",
    );
    fails(
        r#"<scroll_area :inner_frame.inner_margin="none" />"#,
        "this one is required",
    );
}

#[derive(Default)]
struct Picks {
    choice: String,
    maybe: Option<String>,
    /// (id, name, active)
    items: Vec<(u32, String, bool)>,
}
fn picks(template: &str) -> Result<View<Picks>, Error> {
    View::<Picks>::builder()
        .model("choice", |s| s.choice.clone(), |s, v| s.choice = v)
        .model("maybe", |s| s.maybe.clone(), |s, v| s.maybe = v)
        .list(
            "items",
            |s| Box::new(s.items.iter()),
            |s, id| s.items.iter_mut().find(|i| i.0 == *id),
            |i| i.0,
            |row| {
                row.bind("id", |_, i| i.0.to_string())
                    .bind("name", |_, i| i.1.clone())
                    .bind("active", |_, i| i.2)
            },
        )
        .load(Source::inline("picks.ecml", template))
}
fn picks_state() -> Picks {
    Picks {
        items: vec![
            (1, "Alpha".into(), true),
            (2, "Beta".into(), false),
            (3, "Gamma".into(), true),
        ],
        ..Default::default()
    }
}
/// Where each text is painted.
fn text_at(out: &egui::FullOutput) -> HashMap<String, Pos2> {
    out.shapes
        .iter()
        .filter_map(|c| match &c.shape {
            egui::Shape::Text(t) => Some((
                t.galley.text().to_owned(),
                t.pos + t.galley.rect.center().to_vec2(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn choices_repeat_and_branch_like_any_element() {
    let ctx = light_ctx();
    let mut v = picks(
        r#"<segmented_control e-model="choice">
            <choice value="">All</choice>
            <choice e-for="item in items" :value="item.id">{{ item.name }}</choice>
            <template e-for="item in items">
                <choice e-if="item.active" :value="'on-' ">x</choice>
            </template>
        </segmented_control>"#,
    );
    // Two active rows give the same constant value: a duplicate found when drawing.
    let mut state = picks_state();
    let out = output(&ctx, v.as_mut().unwrap(), &mut state, vec![]);
    let v = v.as_mut().unwrap();
    let shown = text_at(&out);
    for label in ["All", "Alpha", "Beta", "Gamma", "x"] {
        assert!(shown.contains_key(label), "{label} in {shown:?}");
    }
    let error = v.last_error().expect("a duplicate value");
    assert!(
        error.message.contains("duplicate choice value 'on-'"),
        "{error}"
    );

    click_at(&ctx, v, &mut state, shown["Beta"]);
    assert_eq!(state.choice, "2", ":value comes from the row");
    // An empty list leaves the static choice.
    state.items.clear();
    let out = output(&ctx, v, &mut state, vec![]);
    assert!(text_at(&out).contains_key("All"));
    assert!(v.last_error().is_none(), "the error clears");
}

#[test]
fn select_writes_the_chosen_value_and_shows_its_label() {
    let ctx = light_ctx();
    let mut v = picks(
        r#"<layout>
            <select id="pick" e-model="choice" width="200.0">
                <choice value="none">Nothing</choice>
                <template e-for="item in items">
                    <choice e-if="item.active" :value="item.id">{{ item.name }}</choice>
                </template>
            </select>
            <select id="maybe" e-model="maybe" hint_text="Pick one" invalid>
                <choice e-for="item in items" :value="item.name">{{ item.name }}</choice>
            </select>
        </layout>"#,
    )
    .unwrap();
    let mut state = picks_state();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let shown = text_at(&out);
    assert!(shown.contains_key("Pick one"), "None shows the placeholder");
    assert!(
        shown.contains_key("Select..."),
        "no match shows Rust's placeholder"
    );
    assert_eq!(v.response("pick").unwrap().rect.width(), 200.0);

    // Open the first select, then choose Gamma; Beta is filtered out by e-if.
    let pos = v.response("pick").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let shown = text_at(&out);
    assert!(shown.contains_key("Nothing") && !shown.contains_key("Beta"));
    click_at(&ctx, &mut v, &mut state, shown["Gamma"]);
    assert_eq!(state.choice, "3");
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let shown = text_at(&out);
    assert!(
        shown.contains_key("Gamma") && !shown.contains_key("Nothing"),
        "closed, showing the label"
    );

    // An Option<String> model is written as Some.
    let pos = v.response("maybe").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let beta = text_at(&out)["Beta"];
    click_at(&ctx, &mut v, &mut state, beta);
    assert_eq!(state.maybe.as_deref(), Some("Beta"));
    assert!(v.last_error().is_none());
}

#[test]
fn navigation_marks_the_model_item_current_and_writes_the_clicked_one() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = picks(
        r#"<layout main_dir="left_to_right">
            <navigation id="nav" e-model="choice" aria_label="Pages" text.font.weight="bold" min_height="40.0">
                <nav_item value="none">Home</nav_item>
                <template e-for="item in items">
                    <nav_item e-if="item.active" :value="item.id">{{ item.name }}</nav_item>
                </template>
            </navigation>
        </layout>"#,
    )
    .unwrap();
    let mut state = picks_state();
    state.choice = "none".into();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let shown = text_at(&out);
    assert!(shown.contains_key("Home") && shown.contains_key("Gamma"));
    assert!(!shown.contains_key("Beta"), "e-if filters items");
    assert!(
        shown["Gamma"].y > shown["Home"].y,
        "items stack in a row parent"
    );
    let nodes = access_nodes(&out);
    assert!(
        nodes
            .iter()
            .any(|n| n.role() == Role::Navigation && n.label() == Some("Pages")),
        "a navigation landmark named by aria_label"
    );
    let home = nodes
        .iter()
        .find(|n| n.role() == Role::Link && n.label() == Some("Home"))
        .expect("items are links");
    assert_eq!(
        home.aria_current(),
        Some(egui::accesskit::AriaCurrent::Page)
    );
    click_at(&ctx, &mut v, &mut state, shown["Gamma"]);
    assert_eq!(state.choice, "3");
    assert!(v.last_error().is_none());
}

#[test]
fn navigation_items_are_checked() {
    let fails = |template: &str, expected: &str| {
        let error = picks(template).err().expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    };
    fails(
        r#"<navigation e-model="choice"><nav_item value="a">A</nav_item></navigation>"#,
        "needs aria_label",
    );
    fails(
        r#"<navigation e-model="choice" aria_label="N"><nav_item value="a">A</nav_item><choice value="b">B</choice></navigation>"#,
        "holds only <nav_item> and <template>",
    );
    fails(
        r#"<select e-model="choice"><choice value="b">B</choice><nav_item value="a">A</nav_item></select>"#,
        "holds only <choice>",
    );
    fails(
        r#"<layout><nav_item value="a">A</nav_item></layout>"#,
        "belongs in <navigation>",
    );
    fails(
        r#"<navigation e-model="choice" aria_label="N"><nav_item value="a" /></navigation>"#,
        "needs text",
    );
    fails(
        r#"<navigation e-model="choice" aria_label="N"><nav_item value="a">A</nav_item><nav_item value="a">B</nav_item></navigation>"#,
        "duplicate nav_item value 'a'",
    );
    fails(
        r#"<navigation e-model="choice" aria_label="N" current_kind="tab"><nav_item value="a">A</nav_item></navigation>"#,
        "must be one of",
    );
}

#[test]
fn choice_containers_are_checked() {
    let fails = |template: &str, expected: &str| {
        let error = picks(template).err().expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    };
    fails(
        r#"<select e-model="choice"><choice value="a">A</choice><template><text /></template></select>"#,
        "<select> holds only <choice> and <template>",
    );
    fails(
        r#"<select e-model="choice"><template id="t"><choice value="a">A</choice></template></select>"#,
        "among choices takes no id",
    );
    fails(
        r#"<select e-model="choice"><choice e-for="item in items" e-if="item.active" :value="item.id">x</choice></select>"#,
        "cannot be combined with e-for",
    );
    fails(
        r#"<select e-model="choice"><template><choice value="a">A</choice><choice value="a">B</choice></template></select>"#,
        "duplicate choice value 'a'",
    );
    fails(
        r#"<select e-model="choice"><template /></select>"#,
        "at least one <choice",
    );
    fails(
        r#"<select e-model="choice"><choice :value="item.id">x</choice></select>"#,
        "not a loop alias",
    );
}

#[derive(Default)]
struct Inputs {
    volume: f32,
    lo: f32,
    hi: f32,
    note: String,
    other: String,
    rows: u8,
    cancels: usize,
    blurs: usize,
}
fn inputs(template: &str) -> Result<View<Inputs>, Error> {
    View::<Inputs>::builder()
        .model("volume", |s| s.volume, |s, v| s.volume = v)
        .model("note", |s| s.note.clone(), |s, v| s.note = v)
        .model("other", |s| s.other.clone(), |s, v| s.other = v)
        .bind("lo", |s| s.lo)
        .bind("hi", |s| s.hi)
        .bind("rows", |s| s.rows)
        .bind("none_rows", |_| None::<u8>)
        .on("cancel", |s| s.cancels += 1)
        .on("blur", |s| s.blurs += 1)
        .load(Source::inline("inputs.ecml", template))
}

#[test]
fn slider_writes_its_model_once_and_reports_an_empty_bound_range() {
    let ctx = light_ctx();
    let mut v = inputs(
        r#"<layout>
            <slider id="fixed" e-model="volume" min="0.0" max="10.0" step="1.0" width="120.0" />
            <slider id="bound" e-model="volume" :min="lo" :max="hi" />
        </layout>"#,
    )
    .unwrap();
    let mut state = Inputs {
        hi: 1.0,
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(v.response("fixed").unwrap().rect.width(), 120.0);
    v.response("fixed").unwrap().request_focus();
    frame(&ctx, &mut v, &mut state, vec![], false);
    // Each pass draws the slider again; the key moves it once.
    frame(
        &ctx,
        &mut v,
        &mut state,
        vec![key(egui::Key::ArrowRight)],
        true,
    );
    assert_eq!(state.volume, 1.0);
    frame(&ctx, &mut v, &mut state, vec![key(egui::Key::End)], true);
    // The bound slider's range is 0..=1, so drawing it clamps the shared model.
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.volume, 1.0);
    assert!(v.last_error().is_none());

    state.hi = 0.0;
    frame(&ctx, &mut v, &mut state, vec![], false);
    let error = v.last_error().expect("empty range");
    assert!(
        error
            .message
            .contains("'max' is 0.0, but must be greater than 'min' (0.0)"),
        "{error}"
    );
    assert_eq!(error.line, 3);
    state.hi = 2.0;
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(
        v.last_error().is_none(),
        "the error clears once the range is fixed"
    );
}

#[test]
fn multiline_text_edit_inserts_newlines_grows_to_max_rows_and_cancels_on_escape() {
    let ctx = light_ctx();
    let mut v = inputs(
        r#"<layout>
            <text_edit id="note" e-model="note" multiline desired_rows="2" @cancel="cancel" @blur="blur" />
            <text id="after_note">a</text>
            <text_edit e-model="other" multiline desired_rows="2" max_rows="3" />
            <text id="after_three">b</text>
            <text_edit e-model="other" multiline desired_rows="2" :max_rows="none_rows" />
            <text id="after_none">c</text>
            <text_edit e-model="other" multiline :desired_rows="rows" />
            <text id="after_bound">d</text>
        </layout>"#,
    )
    .unwrap();
    let mut state = Inputs {
        other: "1\n2\n3\n4\n5\n6\n7".into(),
        rows: 1,
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    let y = |v: &View<Inputs>, id: &str| v.response(id).unwrap().rect.top();
    let height = |v: &View<Inputs>, above: &str, below: &str| y(v, below) - y(v, above);
    let three = height(&v, "after_note", "after_three");
    let unlimited = height(&v, "after_three", "after_none");
    let default = height(&v, "after_none", "after_bound");
    assert!(
        three < default && default < unlimited,
        "3 rows {three}, Style's 5 rows {default}, unlimited {unlimited}"
    );

    v.response("note").unwrap().request_focus();
    frame(&ctx, &mut v, &mut state, vec![], false);
    let empty = y(&v, "after_note");
    frame(
        &ctx,
        &mut v,
        &mut state,
        vec![
            Event::Text("a".into()),
            key(egui::Key::Enter),
            Event::Text("b".into()),
        ],
        true,
    );
    assert_eq!(state.note, "a\nb", "Enter starts a new line, typed once");
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(v.response("note").unwrap().has_focus());
    assert_eq!(y(&v, "after_note"), empty, "two lines fit the two rows");
    frame(
        &ctx,
        &mut v,
        &mut state,
        vec![key(egui::Key::Enter), Event::Text("c".into())],
        false,
    );
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(y(&v, "after_note") > empty, "a third line grows it");
    frame(&ctx, &mut v, &mut state, vec![key(egui::Key::Escape)], true);
    assert_eq!((state.cancels, state.blurs), (1, 0));
    assert!(!v.response("note").unwrap().has_focus());
}

#[test]
fn aria_label_names_select_slider_and_text_edits() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = inputs(
        r#"<layout>
            <slider e-model="volume" min="0.0" max="1.0" aria_label="Volume" />
            <text_edit e-model="note" hint_text="Type to search" aria_label="Search" />
            <text_edit e-model="other" multiline :aria_label="'Notes'" />
        </layout>"#,
    )
    .unwrap();
    let mut picks = picks(
        r#"<select e-model="choice" aria_label="Project"><choice value="1">One</choice></select>"#,
    )
    .unwrap();
    let mut state = Inputs::default();
    let mut pick_state = picks_state();
    let mut output = ctx.run_ui(RawInput::default(), |ui| {
        v.show(ui, &mut state);
        picks.show(ui, &mut pick_state);
    });
    output.textures_delta.clear();
    let nodes = output
        .platform_output
        .accesskit_update
        .expect("accesskit enabled")
        .nodes;
    let name = |role: Role| {
        nodes
            .iter()
            .find(|(_, n)| n.role() == role)
            .and_then(|(_, n)| n.label().map(str::to_owned))
    };
    assert_eq!(name(Role::Slider).as_deref(), Some("Volume"));
    assert_eq!(name(Role::ComboBox).as_deref(), Some("Project"));
    assert_eq!(name(Role::TextInput).as_deref(), Some("Search"));
    assert_eq!(name(Role::MultilineTextInput).as_deref(), Some("Notes"));
}

#[test]
fn slider_and_multiline_attributes_are_checked() {
    let fails = |template: &str, expected: &str| {
        let error = inputs(template).err().expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    };
    fails(
        r#"<slider e-model="volume" max="1.0" />"#,
        "<slider> needs 'min'",
    );
    fails(
        r#"<slider e-model="volume" min="0.0" />"#,
        "<slider> needs 'max'",
    );
    fails(
        r#"<slider e-model="volume" min="1.0" max="1.0" />"#,
        "'max' is 1.0, but must be greater than 'min' (1.0)",
    );
    fails(
        r#"<slider e-model="volume" min="0.0" max="1.0" step="0.0" />"#,
        "'step' must be greater than 0",
    );
    fails(
        r#"<slider e-model="volume" min="0.0" max="1.0" step="-1.0" />"#,
        "'step' must be at least 0.0",
    );
    fails(r#"<slider e-model="note" min="0.0" max="1.0" />"#, "f32");
    fails(
        r#"<slider e-model="volume" min="0.0" max="1.0" :width="none" />"#,
        "this one is required",
    );
    fails(
        r#"<text_edit e-model="note" desired_rows="3" />"#,
        "'desired_rows' needs a multiline <text_edit>; add 'multiline'",
    );
    fails(
        r#"<text_edit e-model="note" :max_rows="rows" />"#,
        "':max_rows' needs a multiline",
    );
    fails(
        r#"<text_edit e-model="note" multiline desired_rows="0" />"#,
        "'desired_rows' must be at least 1",
    );
    fails(
        r#"<text_edit e-model="note" multiline desired_rows="4" max_rows="3" />"#,
        "'max_rows' is 3, but must be at least 'desired_rows' (4)",
    );
    fails(
        r#"<text_edit e-model="note" multiline password />"#,
        "passwords are single-line",
    );
    fails(
        r#"<text_edit e-model="note" multiline @submit="blur" />"#,
        "Enter starts a new line",
    );
    fails(
        r#"<text_edit e-model="note" :multiline="rows" />"#,
        "unknown attribute ':multiline'",
    );
    fails(
        r#"<text_edit e-model="note" multiline="yes" />"#,
        "'multiline' must be one of true, false",
    );
}

#[derive(Default)]
struct Form {
    name: String,
    notify: bool,
    notify_writes: usize,
    filter: String,
}
fn form(template: &str) -> Result<View<Form>, Error> {
    View::<Form>::builder()
        .model("name", |s| s.name.clone(), |s, v| s.name = v)
        .model(
            "notify",
            |s| s.notify,
            |s, v| {
                s.notify = v;
                s.notify_writes += 1;
            },
        )
        .model("filter", |s| s.filter.clone(), |s, v| s.filter = v)
        .load(Source::inline("form.ecml", template))
}
/// Clicks a horizontal field's label, near the left edge of the field's row.
fn click_label(ctx: &egui::Context, v: &mut View<Form>, state: &mut Form, field: &str) {
    let rect = v.response(field).unwrap().rect;
    click_at(
        ctx,
        v,
        state,
        egui::pos2(rect.left() + 4.0, rect.center().y),
    );
    // The label asks the control to act; it does so on the next pass.
    frame(ctx, v, state, vec![], true);
}

#[test]
fn field_label_focuses_its_control_and_toggles_a_switch_once() {
    let ctx = light_ctx();
    let mut v = form(
        r#"<layout>
            <field id="name_field" label="Name"><text_edit id="name" e-model="name" /></field>
            <field id="notify_field" label="Notify"><switch e-model="notify" /></field>
        </layout>"#,
    )
    .unwrap();
    let mut state = Form::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    click_label(&ctx, &mut v, &mut state, "name_field");
    let name = v.response("name").unwrap().id;
    assert_eq!(ctx.memory(|m| m.focused()), Some(name));
    click_label(&ctx, &mut v, &mut state, "notify_field");
    assert!(state.notify);
    assert_eq!(
        state.notify_writes, 1,
        "each pass draws the switch; one click writes once"
    );
    click_label(&ctx, &mut v, &mut state, "notify_field");
    assert!(!state.notify);
    assert_eq!(state.notify_writes, 2);
    assert!(v.last_error().is_none());
}

#[test]
fn field_label_names_its_control_and_a_segmented_control_group() {
    use egui::accesskit::Role;
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let mut v = form(
        r#"<layout>
            <field label="Name of {{ name }}"><text_edit e-model="name" /></field>
            <field label="Show" direction="vertical">
                <segmented_control e-model="filter">
                    <choice value="all">All</choice>
                    <choice value="done">Done</choice>
                </segmented_control>
            </field>
        </layout>"#,
    )
    .unwrap();
    let mut state = Form {
        name: "Ada".into(),
        ..Default::default()
    };
    let nodes = output(&ctx, &mut v, &mut state, vec![])
        .platform_output
        .accesskit_update
        .expect("accesskit enabled")
        .nodes;
    let name_of = |role: Role| -> String {
        let (_, node) = nodes
            .iter()
            .find(|(_, n)| n.role() == role)
            .unwrap_or_else(|| panic!("a {role:?} node"));
        node.labelled_by()
            .iter()
            .map(|id| {
                let (_, label) = nodes.iter().find(|(n, _)| n == id).expect("label node");
                label
                    .label()
                    .or(label.value())
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect()
    };
    assert_eq!(name_of(Role::TextInput), "Name of Ada");
    assert_eq!(name_of(Role::RadioGroup), "Show");
}

#[test]
fn field_direction_label_width_and_label_style() {
    let ctx = light_ctx();
    let mut v = form(
        r#"<layout>
            <field id="wide" label="Wide"><text_edit id="wide_input" e-model="name" /></field>
            <field id="narrow" label="N" label_width="40.0"><text_edit id="narrow_input" e-model="name" /></field>
            <field id="above" label="Above" direction="vertical" label_style.size="sm" label_style.font.weight="bold">
                <text_edit id="above_input" e-model="name" />
            </field>
            <checkbox e-model="notify" label_style.size="lg">Remember</checkbox>
        </layout>"#,
    )
    .unwrap();
    let mut state = Form::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let left = |id: &str| v.response(id).unwrap().rect.left();
    let spacing = ctx.global_style().spacing.item_spacing.x;
    assert_eq!(left("wide_input") - left("wide"), 120.0 + spacing);
    assert_eq!(left("narrow_input") - left("narrow"), 40.0 + spacing);
    // A vertical label sits above its control, which starts at the field's left edge.
    assert_eq!(left("above_input"), left("above"));
    assert!(
        v.response("above_input").unwrap().rect.top() > v.response("above").unwrap().rect.top()
    );
    let t = theme();
    let shapes = text_shapes(&out);
    let font = |text: &str| shapes[text].job.sections[0].format.font_id.clone();
    assert_eq!(font("Wide").size, t.text_size.md);
    assert_eq!(font("Above").size, t.text_size.sm);
    assert_eq!(
        font("Above").family,
        crate::font::egui_family(&ctx, None, FontWeight::Bold, false,)
    );
    assert_eq!(font("Remember").size, t.text_size.lg);
    assert!(v.last_error().is_none());
}

#[test]
fn field_attributes_and_children_are_checked() {
    let switch = r#"<switch e-model="notify" />"#;
    for (template, expected) in [
        (r#"<field label="A" />"#.to_owned(), "but has 0 elements"),
        (
            format!(r#"<field label="A">{switch}{switch}</field>"#),
            "but has 2 elements",
        ),
        (
            r#"<field label="A"><text>x</text></field>"#.to_owned(),
            "<field> labels a control",
        ),
        (
            r#"<field label="A"><layout /></field>"#.to_owned(),
            "<field> labels a control",
        ),
        (format!("<field>{switch}</field>"), "needs 'label'"),
        (
            r#"<field label="A"><switch e-if="notify" e-model="notify" /></field>"#.to_owned(),
            "takes no e-if; put it on the <field>",
        ),
        (
            format!(r#"<field label="A" direction="vertical" label_width="80.0">{switch}</field>"#),
            "only applies to a horizontal <field>",
        ),
        (
            format!(r#"<field label="A" direction="diagonal">{switch}</field>"#),
            "'direction' must be one of horizontal, vertical",
        ),
        (
            format!(r#"<field label="A" label_style.size="huge">{switch}</field>"#),
            "'label_style.size' must be one of",
        ),
        (
            format!(r#"<field label="A" label_style.selectable="true">{switch}</field>"#),
            "unknown attribute 'label_style.selectable'",
        ),
        (
            format!(r#"<field label="A">x{switch}</field>"#),
            "text content is only allowed",
        ),
        (
            r#"<checkbox e-model="notify" label_style.size="sm" />"#.to_owned(),
            "'label_style.size' styles the checkbox's text, so it needs text content",
        ),
        (
            r#"<checkbox e-model="notify" label_style.truncate="true">A</checkbox>"#.to_owned(),
            "unknown attribute 'label_style.truncate'",
        ),
    ] {
        let error = form(&template)
            .err()
            .unwrap_or_else(|| panic!("{template}"));
        assert!(error.message.contains(expected), "{template}: {error}");
    }
    // The bool shorthand, a dynamic direction with a width, and a styled checkbox load.
    for template in [
        format!(r#"<field label="A" label_style.underline>{switch}</field>"#),
        format!(
            r#"<field label="A" :direction="notify ? 'vertical' : 'horizontal'" label_width="80.0">{switch}</field>"#
        ),
        r#"<checkbox e-model="notify" :label_style.strikethrough="notify">Done</checkbox>"#
            .to_owned(),
    ] {
        form(&template).unwrap_or_else(|error| panic!("{template}: {error}"));
    }
}

// ---- dialog and drawer ----

#[derive(Default)]
struct Modal {
    open: bool,
    /// While true, the setter keeps the modal open: unsaved changes veto closing.
    dirty: bool,
    /// Every write to `open`, including vetoed ones.
    writes: usize,
    saved: usize,
}
fn modal(template: &str) -> Result<View<Modal>, Error> {
    modal_files(&[("modal.ecml", template)])
}
fn modal_files(sources: &[(&str, &str)]) -> Result<View<Modal>, Error> {
    let builder = View::<Modal>::builder()
        .model(
            "open",
            |s| s.open,
            |s, open| {
                s.writes += 1;
                if open || !s.dirty {
                    s.open = open;
                }
            },
        )
        .on("save", |s| s.saved += 1);
    files(builder, sources)
}
fn press(ctx: &egui::Context, v: &mut View<Modal>, state: &mut Modal, key: egui::Key) {
    frame(ctx, v, state, vec![self::key(key)], true);
}

#[test]
fn dialog_close_requests_write_false_once_and_take_no_space() {
    let ctx = light_ctx();
    let template = r#"<layout>
        <text id="before">Before</text>
        <dialog id="dialog" e-model="open" title="Delete?">
            <text>Gone for good.</text>
            <template #footer>
                <button id="cancel" @click="$close">Cancel</button>
            </template>
        </dialog>
        <text id="after">After</text>
    </layout>"#;
    let mut v = modal(template).unwrap();
    let mut state = Modal::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    let closed_gap =
        v.response("after").unwrap().rect.top() - v.response("before").unwrap().rect.bottom();
    assert!(
        v.response("dialog").is_none(),
        "nothing is drawn while closed"
    );

    state.open = true;
    for _ in 0..2 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    let open_gap =
        v.response("after").unwrap().rect.top() - v.response("before").unwrap().rect.bottom();
    assert_eq!(
        open_gap, closed_gap,
        "the dialog takes no space in its parent"
    );
    assert!(v.response("dialog").is_some());

    press(&ctx, &mut v, &mut state, egui::Key::Escape);
    assert!(!state.open, "Escape closes");
    assert_eq!(
        state.writes, 1,
        "one close request writes once across passes"
    );

    state.open = true;
    frame(&ctx, &mut v, &mut state, vec![], false);
    frame(&ctx, &mut v, &mut state, vec![], false);
    click_at(&ctx, &mut v, &mut state, egui::pos2(4.0, 4.0));
    assert!(!state.open, "a backdrop click closes");

    state.open = true;
    frame(&ctx, &mut v, &mut state, vec![], false);
    frame(&ctx, &mut v, &mut state, vec![], false);
    let cancel = v.response("cancel").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, cancel);
    assert!(!state.open, "$close closes");
    assert_eq!(state.writes, 3);
    assert!(v.last_error().is_none());
}

#[test]
fn a_setter_can_veto_closing() {
    let ctx = light_ctx();
    let mut v = modal(
        r#"<dialog e-model="open" title="Edit" close_on_backdrop="false">
            <button id="cancel" @click="$close">Cancel</button>
        </dialog>"#,
    )
    .unwrap();
    let mut state = Modal {
        open: true,
        dirty: true,
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    frame(&ctx, &mut v, &mut state, vec![], false);
    press(&ctx, &mut v, &mut state, egui::Key::Escape);
    assert!(state.open, "the setter kept it open");
    assert_eq!(state.writes, 1, "the setter still saw the request");
    click_at(&ctx, &mut v, &mut state, egui::pos2(4.0, 4.0));
    assert_eq!(state.writes, 1, "close_on_backdrop=false asks nothing");
    state.dirty = false;
    let cancel = v.response("cancel").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, cancel);
    assert!(!state.open);
}

#[test]
fn drawer_slots_header_names_and_close_through_a_component_prop() {
    let ctx = light_ctx();
    ctx.enable_accesskit();
    let actions = r#"define Props {
    on_cancel: fn(),
}
<layout main_dir="right_to_left">
    <button id="save" @click="save">Save</button>
    <button id="cancel" @click="on_cancel">Cancel</button>
</layout>"#;
    let root = r#"import Actions from "./actions.ecml"
<drawer id="drawer" e-model="open" side="left" width="240.0" aria_label="Filters"
        frame.inner_margin="8" close_on_escape="false" animation_duration="0.0">
    <template #header><text id="heading">Custom</text></template>
    <text id="body">Body</text>
    <template #footer><Actions id="actions" :on_cancel="$close" /></template>
</drawer>"#;
    let mut v = modal_files(&[("modal.ecml", root), ("actions.ecml", actions)]).unwrap();
    let mut state = Modal {
        open: true,
        ..Default::default()
    };
    for _ in 0..3 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    let drawer = v.response("drawer").unwrap().rect;
    assert!(
        drawer.left().abs() < 1.0 && (drawer.width() - 240.0).abs() < 1.0,
        "{drawer:?}"
    );
    let heading = v.response("heading").unwrap().rect;
    assert!(
        (heading.left() - drawer.left() - 8.0).abs() < 1.0,
        "frame.inner_margin applies"
    );
    let body = v.response("body").unwrap().rect;
    let save = v.response("actions.save").unwrap().rect;
    assert!(heading.bottom() <= body.top() && body.bottom() <= save.top());
    assert!(save.bottom() > 400.0, "the footer sits at the bottom");

    press(&ctx, &mut v, &mut state, egui::Key::Escape);
    assert!(state.open, "close_on_escape=false");
    click_at(&ctx, &mut v, &mut state, save.center());
    assert_eq!(state.saved, 1);
    assert!(state.open);
    let cancel = v.response("actions.cancel").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, cancel);
    assert!(
        !state.open,
        "$close passed to a fn() prop closes the drawer it is drawn in"
    );
    assert!(v.last_error().is_none());
}

#[test]
fn dialog_size_and_frame_attributes_apply_over_the_style() {
    let ctx = light_ctx();
    let mut v = modal(
        r#"<dialog id="dialog" e-model="open" title="Sized" width="300.0"
                   frame.inner_margin="10" frame.stroke.width="0.0">
            <text>Body</text>
        </dialog>"#,
    )
    .unwrap();
    let mut state = Modal {
        open: true,
        ..Default::default()
    };
    for _ in 0..3 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    let width = v.response("dialog").unwrap().rect.width();
    assert!((width - 320.0).abs() < 1.0, "{width}");
}

#[test]
fn dialog_and_drawer_attributes_and_slots_are_checked() {
    for (template, expected) in [
        (r#"<dialog title="A" />"#, "needs e-model"),
        (
            r#"<dialog e-model="open" />"#,
            "needs a name for screen readers",
        ),
        (
            r#"<dialog e-model="open" title="A"><template #header><text>B</text></template></dialog>"#,
            "either 'title'",
        ),
        (
            r#"<drawer e-model="open" aria_label="A" close_aria_label="Close" />"#,
            "needs 'title'",
        ),
        (
            r#"<dialog e-model="open" title="A"><template #aside><text>B</text></template></dialog>"#,
            "has no slot 'aside'",
        ),
        (
            r#"<dialog e-model="open" title="A" visible="false" />"#,
            "takes no visible",
        ),
        (
            r#"<dialog e-model="open" title="A" side="left" />"#,
            "unknown attribute 'side'",
        ),
        (
            r#"<drawer e-model="open" title="A" height="10.0" />"#,
            "unknown attribute 'height'",
        ),
        (
            r#"<drawer e-model="open" title="A" side="top" />"#,
            "'side' must be one of left, right",
        ),
        (
            r#"<button @click="$close">Close</button>"#,
            "belongs inside <dialog> or <drawer>",
        ),
        (r#"<dialog e-model="saved" title="A" />"#, "unknown"),
    ] {
        let error = modal(template).err().expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    }
    // A component no file draws may use $close: its callers may put it in a dialog.
    modal_files(&[
        ("modal.ecml", r#"<text>Root</text>"#),
        ("unused.ecml", r#"<button @click="$close">Close</button>"#),
    ])
    .unwrap();
}

/// Every rectangle drawn, including those grouped with a shadow.
fn rect_shapes(output: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    fn collect(shape: &egui::Shape, out: &mut Vec<egui::epaint::RectShape>) {
        match shape {
            egui::Shape::Rect(rect) => out.push(rect.clone()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut out);
    }
    out
}

#[test]
fn style_fields_apply_over_the_preset_in_schema_order() {
    let ctx = light_ctx();
    let mut v = view(
        r#"<layout>
            <button id="button" metrics.min_height="40.0"
                    :palette.fill="enabled ? $theme.colors.red.l6 : $theme.colors.green.l6">Save</button>
            <switch id="switch" e-model="enabled" width="60.0" height="30.0" />
            <checkbox id="checkbox" e-model="enabled" icon_width="30.0" />
            <text_edit id="edit" e-model="name" min_height="50.0" palette.fill="$theme.colors.blue.l2" />
            <select id="select" e-model="name" min_height="44.0" palette.focus_stroke.width="3.0">
                <choice value="a">A</choice>
            </select>
            <frame id="frame" corner_radius.nw="2" corner_radius="8" fill="$theme.colors.yellow.l3">
                <text>Framed</text>
            </frame>
            <card frame.fill="$theme.colors.orange.l2"><text>Card</text></card>
            <progress value="0.5" track_fill="$theme.colors.gray.l1" fill="$theme.colors.blue.l6" />
            <segmented_control e-model="name" selected.palette.fill="$theme.colors.red.l3">
                <choice value="">Any</choice>
                <choice value="b">B</choice>
            </segmented_control>
            <scroll_area inner_frame.inner_margin="6" outer_frame.fill="$theme.colors.green.l1">
                <text>Scrolled</text>
            </scroll_area>
            <text font.family="NotRegistered">Fallback</text>
        </layout>"#,
    );
    let t = theme();
    let mut state = State {
        enabled: true,
        ..Default::default()
    };
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(v.last_error().is_none(), "{:?}", v.last_error());
    let height = |id: &str| v.response(id).unwrap().rect.height();
    assert!(
        (height("button") - 40.0).abs() < 0.5,
        "{}",
        height("button")
    );
    let switch = v.response("switch").unwrap().rect;
    assert!((switch.width() - 60.0).abs() < 0.5 && (switch.height() - 30.0).abs() < 0.5);
    assert!((height("checkbox") - 30.0).abs() < 0.5);
    assert!((height("edit") - 50.0).abs() < 0.5);
    assert!((height("select") - 44.0).abs() < 0.5);
    let rects = rect_shapes(&out);
    let filled = |color| rects.iter().any(|r| r.fill == color);
    assert!(filled(t.colors.red.l6), "a : value picks by its condition");
    assert!(filled(t.colors.blue.l2));
    assert!(filled(t.colors.orange.l2), "card frame.fill");
    assert!(
        filled(t.colors.gray.l1) && filled(t.colors.blue.l6),
        "progress colors"
    );
    assert!(filled(t.colors.red.l3), "the selected segment");
    assert!(filled(t.colors.green.l1), "scroll_area outer_frame.fill");
    // A whole corner_radius applies before a part, wherever each is written.
    let framed = rects.iter().find(|r| r.fill == t.colors.yellow.l3).unwrap();
    assert_eq!(
        framed.corner_radius,
        egui::CornerRadius {
            nw: 2,
            ne: 8,
            sw: 8,
            se: 8
        }
    );
    assert!(text_shapes(&out).contains_key("Fallback"));

    state.enabled = false;
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(
        rect_shapes(&out)
            .iter()
            .any(|r| r.fill == t.colors.green.l6)
    );
}

#[test]
fn style_field_attributes_are_checked() {
    for (template, expected) in [
        (
            r#"<button metrics.min_height="40">A</button>"#,
            "is an integer",
        ),
        (r#"<button palette.fill="red">A</button>"#, "is not a color"),
        (
            r#"<button content_align="left">A</button>"#,
            "'content_align' must be one of min, center, max",
        ),
        (
            r#"<button palette.nope="$theme.colors.red.l6">A</button>"#,
            "unknown attribute 'palette.nope'",
        ),
        (
            r#"<button focus_ring.width="2.0">A</button>"#,
            "unknown attribute 'focus_ring.width'",
        ),
        (
            r#"<button metrics.min_height="1.0" :metrics.min_height="count">A</button>"#,
            "cannot combine metrics.min_height and :metrics.min_height",
        ),
        (r#"<card frame.corner_radius="2.0" />"#, "is a float"),
        (
            r#"<scroll_area padding="4" />"#,
            "unknown attribute 'padding'",
        ),
        (
            r#"<icon_button padding_x="2.0" />"#,
            "unknown attribute 'padding_x'",
        ),
    ] {
        let error = builder()
            .load(Source::inline("x.ecml", template))
            .err()
            .expect(template);
        assert!(error.message.contains(expected), "{template}: {error}");
    }
}

#[test]
fn style_attributes_list_each_tags_fields() {
    let button = style_attributes("button");
    for name in [
        "metrics.min_height",
        "metrics.corner_radius",
        "metrics.corner_radius.nw",
        "palette.stroke.width",
    ] {
        assert!(button.contains(&name), "{name}");
    }
    assert!(!button.iter().any(|n| n.starts_with("focus_ring")));
    // A whole value comes before its parts, which is the order they apply.
    let at = |name| button.iter().position(|n| *n == name).unwrap();
    assert!(at("metrics.corner_radius") < at("metrics.corner_radius.nw"));
    assert!(style_attributes("text_edit").contains(&"password_toggle_style.palette.hover_fill"));
    assert!(style_attributes("segmented_control").contains(&"unselected.font.size"));
    assert!(style_attributes("frame").contains(&"inner_margin.left"));
    assert!(style_attributes("text").is_empty());
}

#[test]
fn text_edit_is_invalid_draws_the_invalid_border() {
    let ctx = light_ctx();
    let mut v = view(r#"<text_edit e-model="name" :invalid="enabled" />"#);
    let red = theme().colors.red.normal();
    let mut state = State::default();
    for enabled in [true, false] {
        state.enabled = enabled;
        let out = output(&ctx, &mut v, &mut state, vec![]);
        assert!(v.last_error().is_none(), "{:?}", v.last_error());
        let painted = rect_shapes(&out).iter().any(|r| r.stroke.color == red);
        assert_eq!(painted, enabled);
    }
}

// ---- form ----

#[derive(Default)]
struct Signup {
    name: String,
    confirm: String,
    open: bool,
    saved: usize,
    resets: usize,
    rows: Vec<Todo>,
}
fn signup(template: &str) -> Result<View<Signup>, Error> {
    signup_builder().load(Source::inline("form.ecml", template))
}
fn signup_builder() -> Builder<Signup> {
    View::<Signup>::builder()
        .model("name", |s| s.name.clone(), |s, v| s.name = v)
        .model("confirm", |s| s.confirm.clone(), |s, v| s.confirm = v)
        .model("open", |s| s.open, |s, v| s.open = v)
        .validator("required", |s| {
            if s.name.is_empty() {
                Err("Name is required".into())
            } else {
                Ok(())
            }
        })
        .validator("same", |s| {
            if s.confirm == s.name {
                Ok(())
            } else {
                Err("Names differ".into())
            }
        })
        .on("save", |s| s.saved += 1)
        .on("restore", |s| {
            s.resets += 1;
            s.name.clear();
        })
        .list(
            "rows",
            |s| Box::new(s.rows.iter()),
            |s, id| s.rows.iter_mut().find(|t| t.id == *id),
            |t| t.id,
            |rows| {
                rows.model("title", |t| t.title.clone(), |t, v| t.title = v)
                    .validator("titled", |_, t| {
                        if t.title.is_empty() {
                            Err("Title is required".into())
                        } else {
                            Ok(())
                        }
                    })
            },
        )
}
/// Whether the last frame drew an invalid border and an error message.
fn shows_error(ctx: &egui::Context, v: &mut View<Signup>, state: &mut Signup) -> bool {
    let red = theme().colors.red.normal();
    let out = output(ctx, v, state, vec![]);
    rect_shapes(&out).iter().any(|r| r.stroke.color == red)
}
fn texts(output: &egui::FullOutput) -> Vec<String> {
    fn collect(shape: &egui::Shape, out: &mut Vec<String>) {
        match shape {
            egui::Shape::Text(text) => out.push(text.galley.text().to_owned()),
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            _ => {}
        }
    }
    let mut out = vec![];
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut out);
    }
    out
}
const SIGNUP: &str = r#"<form id="f" @submit="save" @reset="restore">
    <field label="Name" validate="required"><text_edit id="name" e-model="name" /></field>
    <layout main_dir="left_to_right">
        <button id="submit" @click="$submit">Save</button>
        <button id="reset" @click="$reset">Reset</button>
    </layout>
</form>"#;

#[test]
fn form_submits_once_every_field_passes_and_shows_errors_after_an_attempt() {
    let ctx = light_ctx();
    let mut v = signup(SIGNUP).unwrap();
    let mut state = Signup::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert!(
        !shows_error(&ctx, &mut v, &mut state),
        "untouched fields show nothing"
    );
    let submit = v.response("submit").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, submit);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 0, "an empty name fails");
    assert!(shows_error(&ctx, &mut v, &mut state));

    state.name = "Alice".into();
    click_at(&ctx, &mut v, &mut state, submit);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 1, "one submit across passes");
    assert!(!shows_error(&ctx, &mut v, &mut state));

    let reset = v.response("reset").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, reset);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!((state.resets, state.name.as_str()), (1, ""));
    assert!(
        !shows_error(&ctx, &mut v, &mut state),
        "a reset forgets the attempt"
    );
    assert!(v.last_error().is_none());
}

#[test]
fn enter_in_a_form_field_submits_unless_disabled() {
    for (enabled, saved) in [("true", 1), ("false", 0)] {
        let ctx = light_ctx();
        let template = SIGNUP.replace("@reset=", &format!("submit_on_enter=\"{enabled}\" @reset="));
        let mut v = signup(&template).unwrap();
        let mut state = Signup {
            name: "Alice".into(),
            ..Default::default()
        };
        frame(&ctx, &mut v, &mut state, vec![], false);
        v.response("name").unwrap().request_focus();
        frame(&ctx, &mut v, &mut state, vec![], false);
        frame(&ctx, &mut v, &mut state, vec![key(egui::Key::Enter)], true);
        frame(&ctx, &mut v, &mut state, vec![], false);
        assert_eq!(state.saved, saved, "submit_on_enter={enabled}");
    }
}

#[test]
fn submit_by_id_from_a_dialog_footer_validates_the_form() {
    let ctx = light_ctx();
    let mut v = signup(
        r#"<dialog e-model="open" title="Sign up">
            <form id="f" @submit="save">
                <field label="Name" validate="required"><text_edit e-model="name" /></field>
                <field label="Again" validate="same"><text_edit e-model="confirm" /></field>
            </form>
            <template #footer><button id="ok" @click="$submit.f">OK</button></template>
        </dialog>"#,
    )
    .unwrap();
    let mut state = Signup {
        open: true,
        ..Default::default()
    };
    for _ in 0..2 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    let ok = v.response("ok").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, ok);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 0);
    // The dialog fades in, so look for the message rather than the border's color.
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(texts(&out).iter().any(|t| t == "Name is required"));

    // A cross-field validator sees the whole state.
    state.name = "Alice".into();
    let ok = v.response("ok").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, ok);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 0, "the names differ");
    state.confirm = "Alice".into();
    // The error messages moved the footer.
    let ok = v.response("ok").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, ok);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 1);
    assert!(v.last_error().is_none());
}

#[test]
fn row_validators_check_each_row_of_a_loop() {
    let ctx = light_ctx();
    let mut v = signup(
        r#"<form id="f" @submit="save">
            <layout e-for="row in rows">
                <field label="Title" validate="row.titled"><text_edit e-model="row.title" /></field>
            </layout>
            <button id="submit" @click="$submit">Save</button>
        </form>"#,
    )
    .unwrap();
    let mut state = Signup {
        rows: vec![todo(1, "One"), todo(2, "")],
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    let submit = v.response("submit").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, submit);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 0, "the second row has no title");
    state.rows[1].title = "Two".into();
    click_at(&ctx, &mut v, &mut state, submit);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 1);
}

#[test]
fn form_mistakes_are_load_errors() {
    for (source, message) in [
        (
            r#"<field label="Name" validate="required"><text_edit e-model="name" /></field>"#,
            "belongs inside <form>",
        ),
        (
            r#"<form><field label="Name" validate="missing"><text_edit e-model="name" /></field></form>"#,
            "unknown validator 'missing'",
        ),
        (
            r#"<form><form /></form>"#,
            "cannot be inside another <form>",
        ),
        (
            r#"<button @click="$submit">Save</button>"#,
            "name the form: $submit.<id>",
        ),
        (
            r#"<layout><text id="t">x</text><button @click="$reset.t">Reset</button></layout>"#,
            "'t' is not a <form>",
        ),
        (
            r#"<button @click="$submit.nowhere">Save</button>"#,
            "no element has id 'nowhere'",
        ),
        (
            r#"<layout><form id="f" e-for="row in rows" /><button @click="$submit.f">Save</button></layout>"#,
            "not one form here",
        ),
    ] {
        let error = signup(source).err().expect(source);
        assert!(error.message.contains(message), "{source}: {error}");
    }
}

#[test]
fn a_rust_widget_learns_whether_its_field_shows_an_error() {
    let seen = std::rc::Rc::new(std::cell::Cell::new(None));
    let record = seen.clone();
    let mut v = View::<Signup>::builder()
        .validator("required", |s| {
            if s.name.is_empty() {
                Err("Name is required".into())
            } else {
                Ok(())
            }
        })
        .widget("probe", move |w| {
            w.show(move |ui, cx| {
                record.set(Some(cx.invalid()));
                ui.button("probe")
            })
        })
        .load(Source::inline(
            "probe.ecml",
            r#"<form>
                <field label="Name" validate="required"><x-probe /></field>
                <button id="submit" @click="$submit">Save</button>
            </form>"#,
        ))
        .unwrap();
    let ctx = light_ctx();
    let mut state = Signup::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(seen.get(), Some(false), "nothing shows before an attempt");
    let submit = v.response("submit").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, submit);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(seen.get(), Some(true));
    state.name = "Alice".into();
    for _ in 0..2 {
        frame(&ctx, &mut v, &mut state, vec![], false);
    }
    assert_eq!(seen.get(), Some(false), "a fixed field is valid again");
}

/// A component wrapping a validated field: the caller chooses the rule.
const CHECKED: &str = r#"define Props {
    label: String,
    value: &mut String,
    rule: Validator,
}
<field :label="label" validate="rule"><text_edit e-model="value" /></field>"#;

#[test]
fn validator_props_check_fields_inside_components() {
    let ctx = light_ctx();
    let mut v = files(
        signup_builder(),
        &[
            (
                "form.ecml",
                r#"import Checked from "./checked.ecml"
import Relay from "./relay.ecml"
<form id="f" @submit="save">
    <Checked label="Name" :value="name" :rule="required" />
    <layout e-for="row in rows">
        <Relay :value="row.title" :rule="row.titled" />
    </layout>
    <button id="submit" @click="$submit">Save</button>
</form>"#,
            ),
            ("checked.ecml", CHECKED),
            (
                "relay.ecml",
                r#"import Checked from "./checked.ecml"
define Props {
    value: &mut String,
    rule: Validator,
}
<Checked label="Title" :value="value" :rule="rule" />"#,
            ),
        ],
    )
    .unwrap();
    let mut state = Signup {
        rows: vec![todo(1, "One"), todo(2, "")],
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    let submit = v.response("submit").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, submit);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 0);
    let out = output(&ctx, &mut v, &mut state, vec![]);
    let shown = texts(&out);
    assert!(shown.iter().any(|t| t == "Name is required"), "{shown:?}");
    assert_eq!(
        shown.iter().filter(|t| *t == "Title is required").count(),
        1,
        "a row validator passed down two components checks its own row"
    );
    state.name = "Alice".into();
    state.rows[1].title = "Two".into();
    let submit = v.response("submit").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, submit);
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(state.saved, 1);
    assert!(v.last_error().is_none());
}

#[test]
fn option_props_are_none_when_left_out_and_some_when_passed() {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = seen.clone();
    let builder = signup_builder()
        .bind("nick", |s: &Signup| {
            (!s.confirm.is_empty()).then(|| s.confirm.clone())
        })
        .widget("probe", move |w| {
            let record = record.clone();
            w.prop::<Option<String>>("label").show(move |ui, cx| {
                record.borrow_mut().push(cx.prop::<Option<String>>("label"));
                ui.label("probe")
            })
        });
    let ctx = light_ctx();
    let mut v = files(
        builder,
        &[
            (
                "form.ecml",
                r#"import Opt from "./opt.ecml"
<layout>
    <Opt id="a" />
    <Opt id="b" label="Hi {{ name }}" :width="200.0" :on_click="save" />
    <Opt id="c" :label="nick" :on_click="none" :rule="none" />
    <form><Opt id="d" :rule="required" /></form>
</layout>"#,
            ),
            (
                "opt.ecml",
                r#"define Props {
    label: Option<String>,
    width: Option<f32>,
    on_click: Option<fn()>,
    rule: Option<Validator>,
}
<layout>
    <x-probe :label="label" />
    <tooltip :text="label"><button id="button" :width="width" @click="on_click">B</button></tooltip>
    <field label="Name" validate="rule"><text_edit e-model="name" /></field>
</layout>"#,
            ),
        ],
    )
    .unwrap();
    let mut state = Signup {
        name: "Ann".into(),
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(
        seen.borrow()[..4],
        [None, Some("Hi Ann".into()), None, None],
        "left out or none is None; text is Some; an empty Option binding is None"
    );
    let width =
        |v: &View<Signup>, id: &str| v.response(&format!("{id}.button")).unwrap().rect.width();
    assert_eq!(width(&v, "b"), 200.0);
    assert!(
        width(&v, "a") < 200.0,
        "an unset width sizes the button by its text"
    );
    for id in ["a", "c", "b"] {
        let at = v.response(&format!("{id}.button")).unwrap().rect.center();
        click_at(&ctx, &mut v, &mut state, at);
    }
    assert_eq!(state.saved, 1, "only the instance given a handler runs one");

    state.confirm = "Nan".into();
    seen.borrow_mut().clear();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(
        seen.borrow()[2],
        Some("Nan".into()),
        "an Option binding passes through"
    );
    assert!(v.last_error().is_none());
}

#[test]
fn validator_and_option_prop_mistakes_are_load_errors() {
    let load = |props: &str, body: &str, root: &str| {
        files(
            signup_builder().widget("act", |w| {
                w.handler::<fn()>("on").show(|ui, _| ui.label("act"))
            }),
            &[
                (
                    "form.ecml",
                    &format!("import C from \"./c.ecml\"\n<form>\n{root}\n</form>"),
                ),
                ("c.ecml", &format!("define Props {{ {props} }}\n{body}")),
            ],
        )
        .err()
        .map(|e| e.message)
        .unwrap_or_default()
    };
    let field = r#"<field label="N" validate="rule"><text_edit e-model="name" /></field>"#;
    for (props, body, root, message) in [
        (
            "rule: Validator",
            field,
            r#"<C rule="required" />"#,
            "pass a validator with :rule",
        ),
        (
            "rule: Validator",
            field,
            r#"<C :rule="save" />"#,
            "unknown validator 'save'",
        ),
        (
            "rule: Validator",
            field,
            r#"<C :rule="none" />"#,
            "declare it as Option<Validator>",
        ),
        (
            "rule: Validator",
            field,
            r#"<C />"#,
            "needs prop 'rule' (Validator)",
        ),
        (
            "on: fn()",
            r#"<button @click="on">B</button>"#,
            r#"<C :on="required" />"#,
            "unknown handler 'required'",
        ),
        (
            "rule: Validator",
            r#"<button @click="rule">B</button>"#,
            r#"<C :rule="required" />"#,
            "prop 'rule' is Validator, not fn()",
        ),
        (
            "on: fn()",
            r#"<field label="N" validate="on"><text_edit e-model="name" /></field>"#,
            r#"<C :on="save" />"#,
            "prop 'on' is fn(), not Validator",
        ),
        (
            "label: Option<String>",
            r#"<text>{{ label }}</text>"#,
            "<C />",
            "only optional attributes and Option props accept",
        ),
        (
            "label: Option<String>",
            r#"<button :aria_label="label">B</button>"#,
            r#"<C :label="1" />"#,
            "not text",
        ),
        (
            "label: Option<i32>",
            r#"<button :width="label">B</button>"#,
            "<C />",
            "has type i32",
        ),
        (
            "on: Option<fn()>",
            r#"<x-act :on="on" />"#,
            r#"<C :on="save" />"#,
            "Option<fn()>, which may be none",
        ),
        (
            "rule: Option<Validator>",
            r#"<button @click="rule">B</button>"#,
            "<C />",
            "prop 'rule' is Option<Validator>, not fn()",
        ),
        (
            "flag: Option<bool>",
            "<text e-if=\"flag\">x</text>",
            "<C />",
            "compare it, as in flag == true",
        ),
        (
            "tint: Option<Color>",
            "<layout />",
            "<C />",
            "Option<Color> is not a prop type",
        ),
        (
            "n: Option<&mut i32>",
            "<layout />",
            "<C />",
            "Option<&mut i32> is not a prop type",
        ),
        (
            "n: Option<i32> = 4",
            "<layout />",
            "<C />",
            "left out, it is none",
        ),
        ("n: Option<i32", "<layout />", "<C />", "expected '>'"),
    ] {
        let got = load(props, body, root);
        assert!(got.contains(message), "{props} / {body} / {root}: {got}");
    }
    // An unset Option<Validator> leaves the field unvalidated, so no form is needed.
    let ok = files(
        signup_builder(),
        &[
            ("form.ecml", "import C from \"./c.ecml\"\n<C />"),
            (
                "c.ecml",
                &format!("define Props {{ rule: Option<Validator> }}\n{field}"),
            ),
        ],
    );
    assert!(ok.is_ok(), "{:?}", ok.err());
    let error = files(
        signup_builder(),
        &[
            (
                "form.ecml",
                "import C from \"./c.ecml\"\n<C :rule=\"required\" />",
            ),
            (
                "c.ecml",
                &format!("define Props {{ rule: Option<Validator> }}\n{field}"),
            ),
        ],
    )
    .err()
    .unwrap();
    assert!(error.message.contains("belongs inside <form>"), "{error}");
}

#[derive(Default)]
struct Steps {
    count: i32,
    rows: Vec<(u32, i32)>,
    maxed: Vec<String>,
}
/// `<x-stepper>` writes its `&mut` prop and runs its `fn()` prop on reaching 2.
fn stepper(w: WidgetBuilder<Steps>) -> Widget<Steps> {
    w.model::<i32>("value")
        .handler::<fn()>("on_max")
        .show(|ui, cx| {
            let value = cx.prop::<i32>("value");
            let response = ui.button(format!("Step {value}"));
            if response.clicked() {
                cx.set("value", value + 1);
                if value + 1 == 2 {
                    cx.call("on_max");
                }
            }
            response
        })
}
fn steps() -> Builder<Steps> {
    View::<Steps>::builder()
        .model("count", |s| s.count, |s, v| s.count = v)
        .on("maxed", |s| s.maxed.push("root".into()))
        .widget("stepper", stepper)
        .list(
            "rows",
            |s| Box::new(s.rows.iter()),
            |s, id| s.rows.iter_mut().find(|r| r.0 == *id),
            |r| r.0,
            |row| {
                row.model("n", |r| r.1, |r, v| r.1 = v)
                    .on("maxed", |s, id: &u32| s.maxed.push(format!("row {id}")))
            },
        )
}

#[test]
fn rust_widgets_take_optional_handlers_and_see_which_slots_are_filled() {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = seen.clone();
    let mut v = files(
        steps().widget("opt", move |w| {
            let record = record.clone();
            w.handler::<Option<fn()>>("on")
                .slots(["default"])
                .show(move |ui, cx| {
                    record
                        .borrow_mut()
                        .push((cx.has_handler("on"), cx.has_slot("default")));
                    let response = ui.button("opt");
                    cx.slot("default", ui);
                    if response.clicked() {
                        cx.call("on");
                    }
                    response
                })
        }),
        &[
            (
                "opt.ecml",
                r#"import C from "./c.ecml"
<layout>
    <x-opt id="a" />
    <x-opt id="b" :on="maxed"><text>filled</text></x-opt>
    <x-opt id="c" :on="none" />
    <C id="d" />
    <C id="e" :on="maxed" />
</layout>"#,
            ),
            (
                "c.ecml",
                "define Props {\n    on: Option<fn()>,\n}\n<x-opt :on=\"on\" />",
            ),
        ],
    )
    .unwrap();
    let ctx = light_ctx();
    let mut state = Steps::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(
        seen.borrow()[..5],
        [
            (false, false),
            (true, true),
            (false, false),
            (false, false),
            (true, false)
        ],
        "left out, none and an unset Option<fn()> prop are no handler"
    );
    for id in ["a", "b", "c", "d", "e"] {
        let at = v
            .response(id)
            .unwrap_or_else(|| panic!("{id}"))
            .rect
            .center();
        click_at(&ctx, &mut v, &mut state, at);
    }
    assert_eq!(
        state.maxed,
        ["root", "root"],
        "only the handlers passed run"
    );
}

#[test]
fn rust_widgets_get_a_stable_id_per_tag_and_per_row() {
    let ids = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = ids.clone();
    let mut v = steps()
        .widget("probe", move |w| {
            let record = record.clone();
            w.show(move |ui, cx| {
                record.borrow_mut().push(cx.id());
                ui.label("probe")
            })
        })
        .load(Source::inline(
            "ids.ecml",
            r#"<layout>
                <x-probe />
                <x-probe />
                <layout e-for="row in rows"><x-probe /></layout>
            </layout>"#,
        ))
        .unwrap();
    let ctx = light_ctx();
    let mut state = Steps {
        rows: vec![(1, 0), (2, 0)],
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    let first: Vec<_> = ids.borrow_mut().drain(..).collect();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(first.len(), 4);
    assert_eq!(*ids.borrow(), first, "the same every frame");
    let unique: std::collections::HashSet<_> = first.iter().collect();
    assert_eq!(unique.len(), 4, "one per tag and per row");
}

#[test]
fn rust_widgets_write_mut_props_and_run_fn_props() {
    let ctx = light_ctx();
    let mut v = steps()
        .load(
            Source::inline(
                "steps.ecml",
                r#"import Wrapped from "./wrapped.ecml"
                <layout>
                    <x-stepper id="root" :value="count" :on_max="maxed" />
                    <Wrapped id="wrapped" :value="count" :on_max="maxed" />
                    <layout e-for="row in rows">
                        <x-stepper id="row" :value="row.n" :on_max="row.maxed" />
                    </layout>
                </layout>"#,
            )
            .with_import(
                "wrapped.ecml",
                r#"define Props { value: &mut i32, on_max: fn() }
                <x-stepper id="inner" :value="value" :on_max="on_max" />"#,
            ),
        )
        .unwrap();
    let mut state = Steps {
        rows: vec![(7, 0)],
        ..Default::default()
    };
    frame(&ctx, &mut v, &mut state, vec![], false);
    let pos = v.response("root").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert_eq!(state.count, 1, "one write despite two passes");
    assert!(state.maxed.is_empty());
    let pos = v.response("wrapped").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    assert_eq!(state.count, 2, "a &mut prop passes the path through");
    assert_eq!(
        state.maxed,
        ["root"],
        "a fn() prop runs the caller's handler"
    );
    let pos = v.row_response("row", &7u32).unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    click_at(&ctx, &mut v, &mut state, pos);
    assert_eq!(state.rows, [(7, 2)], "row writes reach the row");
    assert_eq!(state.maxed, ["root", "row 7"]);
    assert!(v.last_error().is_none());
}

#[test]
fn rust_widget_mut_and_fn_props_are_checked_at_load() {
    let load = |template: &str| {
        steps()
            .load(Source::inline("steps.ecml", template))
            .err()
            .expect("an error")
            .message
    };
    let message = load(r#"<x-stepper value="count" :on_max="maxed" />"#);
    assert!(
        message.contains("needs prop 'value' (&mut i32); pass a name with :value"),
        "{message}"
    );
    let message = load(r#"<x-stepper :value="count" />"#);
    assert!(message.contains("needs prop 'on_max' (fn())"), "{message}");
    let message = load(r#"<x-stepper :value="nope" :on_max="maxed" />"#);
    assert!(message.contains("nope"), "{message}");
    let message = load(r#"<x-stepper :value="count" :on_max="nope" />"#);
    assert!(message.contains("unknown handler 'nope'"), "{message}");
    let error = View::<Steps>::builder()
        .widget("bad", |w| {
            w.model::<Option<i32>>("v").show(|ui, _| ui.label(""))
        })
        .load(Source::inline("steps.ecml", "<text>x</text>"))
        .err()
        .expect("an Option model");
    assert!(
        error
            .message
            .contains("model prop 'v' on widget 'bad' is an Option"),
        "{error}"
    );
}

/// A widget that draws `label`, so tests see which namespace a tag resolved in.
fn badge(label: &'static str) -> impl FnOnce(WidgetBuilder<Steps>) -> Widget<Steps> {
    move |w| w.show(move |ui, _| ui.label(label))
}
/// `egcpkg_a`: a card drawing its own `<x-badge>` and a stepper over the caller's model.
fn package_a() -> Package<Steps> {
    Package::inline("egcpkg_a")
        .widget("badge", badge("a badge"))
        .widget("step", stepper)
        .with_file(
            "card.ecml",
            r#"import Title from "./parts/title.ecml"
            define Props { value: &mut i32, on_max: fn() }
            <layout>
                <Title />
                <x-badge />
                <x-step id="step" :value="value" :on_max="on_max" />
            </layout>"#,
        )
        .with_file("parts/title.ecml", "<text>A title</text>")
}
fn package_view(packages: Vec<Package<Steps>>, root: &str) -> Result<View<Steps>, Error> {
    packages
        .into_iter()
        .fold(
            steps().widget("badge", badge("app badge")),
            Builder::package,
        )
        .load(Source::inline("app.ecml", root))
}

#[test]
fn package_files_see_their_own_widgets_and_reach_the_app_through_props() {
    let ctx = light_ctx();
    let mut v = package_view(
        vec![package_a()],
        r#"import Card from "egcpkg_a/card.ecml"
        <layout>
            <x-badge />
            <Card id="card" :value="count" :on_max="maxed" />
        </layout>"#,
    )
    .unwrap();
    let mut state = Steps::default();
    let texts = text_shapes(&output(&ctx, &mut v, &mut state, vec![]));
    for text in ["app badge", "a badge", "A title"] {
        assert!(texts.contains_key(text), "{text}");
    }
    let pos = v.response("card.step").unwrap().rect.center();
    click_at(&ctx, &mut v, &mut state, pos);
    click_at(&ctx, &mut v, &mut state, pos);
    assert_eq!(state.count, 2);
    assert_eq!(state.maxed, ["root"]);
    assert!(v.last_error().is_none());
}

#[test]
fn package_dependencies_are_shared_once_and_visible_only_where_declared() {
    let b = || Package::inline("egcpkg_b").with_file("note.ecml", "<text>B note</text>");
    let a = package_a().depends(b()).with_file(
        "uses_b.ecml",
        r#"import Note from "egcpkg_b/note.ecml"
            <Note />"#,
    );
    let ctx = light_ctx();
    // The application registers b too, and imports it directly as well.
    let mut v = package_view(
        vec![a, b()],
        r#"import UsesB from "egcpkg_a/uses_b.ecml"
        import Note from "egcpkg_b/note.ecml"
        <layout><UsesB /><Note /></layout>"#,
    )
    .unwrap();
    let mut state = Steps::default();
    let out = output(&ctx, &mut v, &mut state, vec![]);
    assert!(text_shapes(&out).contains_key("B note"));
    assert!(v.last_error().is_none());
}

#[test]
fn package_mistakes_are_reported_at_load() {
    let error = |packages: Vec<Package<Steps>>, root: &str| {
        package_view(packages, root).err().expect("an error")
    };
    let card = r#"import Card from "egcpkg_a/card.ecml"
        <Card :value="count" :on_max="maxed" />"#;

    let e = error(vec![], card);
    assert!(
        e.message
            .contains("package 'egcpkg_a' is not registered; add .package(egcpkg_a::package())"),
        "{e}"
    );

    for (file, text, expected) in [
        ("leak.ecml", "<text>{{ count }}</text>", "count"),
        (
            "leak.ecml",
            "<x-stepper :value=\"v\" :on_max=\"m\" />",
            "unknown Rust widget 'stepper'",
        ),
        (
            "leak.ecml",
            "import Out from \"../outside.ecml\"\n<Out />",
            "'../outside.ecml' leaves package 'egcpkg_a'",
        ),
        (
            "leak.ecml",
            "import N from \"egcpkg_b/note.ecml\"\n<N />",
            "package 'egcpkg_a' does not depend on 'egcpkg_b'",
        ),
    ] {
        let a = package_a().with_file(file, text);
        let b = Package::inline("egcpkg_b").with_file("note.ecml", "<text>B</text>");
        let e = error(
            vec![a, b],
            r#"import Leak from "egcpkg_a/leak.ecml"
            <Leak />"#,
        );
        assert_eq!(e.file, "egcpkg_a/leak.ecml", "{e}");
        assert!(e.message.contains(expected), "{e}");
    }

    // A dependency is not the application's to import unless it registers it.
    let a =
        package_a().depends(Package::inline("egcpkg_b").with_file("note.ecml", "<text>B</text>"));
    let e = error(vec![a], "import N from \"egcpkg_b/note.ecml\"\n<N />");
    assert!(
        e.message.contains("package 'egcpkg_b' is not registered"),
        "{e}"
    );

    let one = Package::inline("egcpkg_b").with_file("note.ecml", "<text>1</text>");
    let two = Package::inline("egcpkg_b").with_file("note.ecml", "<text>2</text>");
    let e = error(vec![package_a().depends(one), two], "<text>x</text>");
    assert!(
        e.message
            .contains("two different packages are named 'egcpkg_b'"),
        "{e}"
    );

    let e = error(vec![package_a(), package_a()], "<text>x</text>");
    assert!(
        e.message.contains("package 'egcpkg_a' is registered twice"),
        "{e}"
    );

    let e = error(vec![Package::inline("Bad-Name")], "<text>x</text>");
    assert!(e.message.contains("invalid package name 'Bad-Name'"), "{e}");

    let e = error(vec![], "import X from \"/abs.ecml\"\n<X />");
    assert!(e.message.contains("or with a package name"), "{e}");
}

#[test]
fn package_files_on_disk_reload_after_saves() {
    use std::{
        fs,
        time::{Duration, Instant},
    };
    let dir = std::env::temp_dir().join(format!("ecml-package-test-{}", std::process::id()));
    let package = dir.join("egcpkg_disk");
    fs::create_dir_all(&package).unwrap();
    fs::write(package.join("note.ecml"), "<text>old note</text>").unwrap();
    let root = dir.join("app.ecml");
    fs::write(
        &root,
        "import Note from \"egcpkg_disk/note.ecml\"\n<Note />",
    )
    .unwrap();
    let mut view = steps()
        .package(Package::dir("egcpkg_disk", &package))
        .load(Source::file(&root))
        .unwrap();
    let ctx = light_ctx();
    let mut state = Steps::default();
    let out = output(&ctx, &mut view, &mut state, vec![]);
    assert!(text_shapes(&out).contains_key("old note"));
    fs::write(package.join("note.ecml"), "<text>new note</text>").unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        std::thread::sleep(Duration::from_millis(50));
        let out = output(&ctx, &mut view, &mut state, vec![]);
        if text_shapes(&out).contains_key("new note") {
            break;
        }
        assert!(Instant::now() < deadline, "the package file reloads");
    }
    fs::write(package.join("note.ecml"), "<input/>").unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while view.last_error().is_none() {
        std::thread::sleep(Duration::from_millis(50));
        output(&ctx, &mut view, &mut state, vec![]);
        assert!(Instant::now() < deadline, "the broken save is reported");
    }
    assert_eq!(view.last_error().unwrap().file, "egcpkg_disk/note.ecml");
    drop(view);
    fs::remove_dir_all(dir).unwrap();
}

fn many_todos(n: u32) -> Todos {
    Todos {
        todos: (0..n).map(|i| todo(i, &format!("t{i}"))).collect(),
        ..Default::default()
    }
}
const VIRTUAL: &str = r#"<scroll_area id="list" max_height="200.0">
    <text>Above</text>
    <virtual_list>
        <layout e-for="todo in todos" id="row" main_dir="left_to_right">
            <text>{{ todo.probe }}</text>
            <button id="select" @click="todo.select">{{ todo.label }}</button>
        </layout>
    </virtual_list>
</scroll_area>"#;
fn drawn_rows(view: &View<Todos>, n: u32) -> Vec<u32> {
    (0..n)
        .filter(|k| view.row_response("select", k).is_some())
        .collect()
}
/// A trackpad scroll of `dy` points over the list, which moves the content up for `dy` < 0.
fn scroll(ctx: &egui::Context, view: &mut View<Todos>, state: &mut Todos, dy: f32) {
    let over = view.response("list").unwrap().rect.center();
    for _ in 0..10 {
        frame(
            ctx,
            view,
            state,
            vec![
                Event::PointerMoved(over),
                Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: egui::vec2(0.0, dy / 10.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Trackpad,
                    modifiers: Default::default(),
                },
            ],
            false,
        );
    }
    for _ in 0..30 {
        frame(ctx, view, state, vec![], false);
    }
}

#[test]
fn virtual_list_loops_draw_only_the_rows_near_the_view() {
    let ctx = light_ctx();
    let mut view = todo_view(VIRTUAL);
    let mut state = many_todos(1000);
    frame(&ctx, &mut view, &mut state, vec![], false);
    state.seen.borrow_mut().clear();
    frame(&ctx, &mut view, &mut state, vec![], false);
    let rows = drawn_rows(&view, 1000);
    assert!(rows.len() < 30, "drew {} rows", rows.len());
    assert_eq!(rows[0], 0);
    // The rows out of view were not drawn, so their bindings were not read.
    assert_eq!(state.seen.borrow().len(), rows.len());
    // Drawn rows handle events.
    row_click(&ctx, &mut view, &mut state, "select", 3);
    assert_eq!(state.selected, Some(3));
    assert!(view.last_error().is_none());
}

#[test]
fn virtual_list_rows_follow_the_scroll() {
    let ctx = light_ctx();
    let mut view = todo_view(VIRTUAL);
    let mut state = many_todos(1000);
    frame(&ctx, &mut view, &mut state, vec![], false);
    let list = view.response("list").unwrap().rect;
    scroll(&ctx, &mut view, &mut state, -3000.0);
    let rows = drawn_rows(&view, 1000);
    assert!(!rows.contains(&0) && rows.len() < 30, "{rows:?}");
    // The rows drawn are those in view, in order and in place.
    let tops: Vec<_> = rows
        .iter()
        .map(|k| view.row_response("select", k).unwrap().rect.top())
        .collect();
    assert!(tops.windows(2).all(|t| t[0] < t[1]), "{tops:?}");
    assert!(rows.iter().any(|k| {
        let rect = view.row_response("select", k).unwrap().rect;
        list.y_range().contains(rect.top()) && list.y_range().contains(rect.bottom())
    }));
    row_click(&ctx, &mut view, &mut state, "select", rows[rows.len() / 2]);
    assert_eq!(state.selected, Some(rows[rows.len() / 2]));
}

#[test]
fn a_scroll_area_follows_the_bottom_and_takes_requests_through_its_response() {
    let ctx = light_ctx();
    let template = VIRTUAL.replace(
        r#"<scroll_area id="list" max_height="200.0">"#,
        r#"<scroll_area id="list" max_height="200.0" stick_to_bottom>"#,
    );
    let mut view = todo_view(&template);
    let mut state = many_todos(1000);
    let last_row_bottom = |view: &View<Todos>| {
        view.row_response("select", &999)
            .map(|r| r.rect.bottom() - view.response("list").unwrap().rect.bottom())
    };
    for _ in 0..2 {
        frame(&ctx, &mut view, &mut state, vec![], false);
    }
    let bottom = last_row_bottom(&view).expect("the last row is drawn");
    assert!(bottom.abs() < 8.0, "the last row ends the view: {bottom}");

    scroll(&ctx, &mut view, &mut state, 3000.0);
    assert_eq!(last_row_bottom(&view), None, "scrolled up");
    let id = view.response("list").unwrap().id;
    crate::components::scroll_area::scroll_to_bottom(&ctx, id);
    for _ in 0..2 {
        frame(&ctx, &mut view, &mut state, vec![], false);
    }
    assert_eq!(last_row_bottom(&view), Some(bottom), "back at the bottom");
}

#[test]
fn virtual_list_reaches_loops_through_templates_but_not_into_elements() {
    let ctx = light_ctx();
    let mut view = groups()
        .load(Source::inline(
            "groups.ecml",
            r#"<scroll_area max_height="200.0">
                <virtual_list>
                    <template e-for="group in groups">
                        <text>{{ group.name }}</text>
                        <layout e-for="item in group.items" id="item">
                            <button id="remove" @click="item.remove">{{ item.label }}</button>
                        </layout>
                    </template>
                </virtual_list>
            </scroll_area>"#,
        ))
        .unwrap();
    // A first group taller than the view, then many short ones.
    let mut groups = vec![("big".to_owned(), (0..40).map(|i| item(i, "big")).collect())];
    groups.extend((1..300).map(|g| (format!("g{g}"), vec![item(1000 + g, "small")])));
    let mut state = Groups {
        groups,
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    frame(&ctx, &mut view, &mut state, vec![], false);
    // The groups loop is the list's: groups far below are not drawn.
    assert!(view.row_response("remove", &1299).is_none());
    // A group's own loop is in an element, so it draws all its rows.
    assert!((0..40).all(|i| view.row_response("remove", &i).is_some()));
    assert!(view.last_error().is_none());
}

#[test]
fn virtual_list_in_a_package_component_reaches_the_loop_in_its_slot() {
    let ctx = light_ctx();
    let package = Package::inline("egcpkg_v").with_file(
        "list.ecml",
        "define Slots { default, }\n<virtual_list><slot /></virtual_list>",
    );
    let mut view = todos()
        .package(package)
        .load(Source::inline(
            "todos.ecml",
            r#"import List from "egcpkg_v/list.ecml"
            <scroll_area max_height="200.0">
                <List>
                    <layout e-for="todo in todos" id="row" main_dir="left_to_right">
                        <button id="select" @click="todo.select">{{ todo.label }}</button>
                    </layout>
                </List>
            </scroll_area>"#,
        ))
        .unwrap();
    let mut state = many_todos(1000);
    frame(&ctx, &mut view, &mut state, vec![], false);
    frame(&ctx, &mut view, &mut state, vec![], false);
    let rows = drawn_rows(&view, 1000);
    assert!(rows.len() < 30 && rows[0] == 0, "{rows:?}");
}

#[test]
fn virtual_list_attributes_are_checked() {
    let fails = |template: &str, needs: &str| {
        let error = todos()
            .load(Source::inline("v.ecml", template))
            .err()
            .unwrap_or_else(|| panic!("{template} loads"));
        assert!(error.message.contains(needs), "{error}");
    };
    fails(
        r#"<virtual_list overscan="-1.0" />"#,
        "'overscan' must be at least 0.0",
    );
    fails(
        r#"<virtual_list anchor="maybe" />"#,
        "'anchor' must be one of true, false",
    );
    fails(
        r#"<virtual_list size="2" />"#,
        "unknown attribute 'size' on <virtual_list>",
    );
    assert!(
        todos()
            .load(Source::inline(
                "v.ecml",
                r#"<virtual_list overscan="40.0" estimated_height="32.0" anchor="false" />"#,
            ))
            .is_ok()
    );
}

#[test]
fn a_slot_whose_e_if_draws_nothing_this_frame_is_not_filled() {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = seen.clone();
    let mut v = files(
        steps()
            .bind("big", |s| s.count > 1)
            .widget("opt", move |w| {
                let record = record.clone();
                w.slots(["jump"]).show(move |ui, cx| {
                    record.borrow_mut().push(cx.has_slot("jump"));
                    cx.slot("jump", ui);
                    ui.label("x")
                })
            }),
        &[(
            "opt.ecml",
            r#"<x-opt><template #jump><text e-if="big">j</text></template></x-opt>"#,
        )],
    )
    .unwrap();
    let ctx = light_ctx();
    let mut state = Steps::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    state.count = 2;
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(*seen.borrow(), [false, true]);
}

#[test]
fn a_slot_a_component_forwards_unfilled_is_not_filled() {
    let seen = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let record = seen.clone();
    let mut v = files(
        steps().widget("opt", move |w| {
            let record = record.clone();
            w.slots(["jump"]).show(move |ui, cx| {
                record.borrow_mut().push(cx.has_slot("jump"));
                cx.slot("jump", ui);
                ui.label("x")
            })
        }),
        &[
            (
                "opt.ecml",
                r#"import C from "./c.ecml"
<layout>
    <C />
    <C><template #jump><text>j</text></template></C>
</layout>"#,
            ),
            (
                "c.ecml",
                "define Slots {\n    jump,\n}\n<x-opt><template #jump><slot name=\"jump\" /></template></x-opt>",
            ),
        ],
    )
    .unwrap();
    let ctx = light_ctx();
    let mut state = Steps::default();
    frame(&ctx, &mut v, &mut state, vec![], false);
    assert_eq!(seen.borrow()[..2], [false, true]);
}

#[cfg(feature = "markdown")]
mod markdown {
    use super::*;
    use crate::markdown::ElementKind;

    fn page(text: &str) -> Source {
        Source::inline("docs/page.md", text)
    }

    #[test]
    fn ecml_between_paragraphs_uses_the_builders_names() {
        let ctx = light_ctx();
        let mut view = builder()
            .load_markdown(page(
                "# Counter\n\nClick it:\n\n<layout>\n  <button id=\"add\" @click=\"increment\">Add</button>\n\n  <text>{{ count }}</text>\n</layout>\n\nDone.\n",
            ))
            .unwrap();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![], false);
        click(&ctx, &mut view, &mut state, "add");
        assert_eq!(state.count, 1);
    }

    #[test]
    fn front_matter_imports_components_next_to_the_file() {
        let ctx = light_ctx();
        let source = page(
            "---\ntitle: Demo\nimport Demo from \"./demos/demo.ecml\"\n---\n\n<Demo id=\"demo\" />\n",
        )
        .with_import(
            "docs/demos/demo.ecml",
            "<button id=\"inner\" @click=\"increment\">Go</button>",
        );
        let mut view = builder().load_markdown(source).unwrap();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![], false);
        click(&ctx, &mut view, &mut state, "demo");
        assert_eq!(state.count, 1);
    }

    #[test]
    fn previews_draw_their_code_and_ids_stay_unique_across_blocks() {
        let ctx = light_ctx();
        let mut view = builder()
            .load_markdown(page(
                "```ecml preview\n<button id=\"go\" @click=\"increment\">Go</button>\n```\n\n```ecml\n<button id=\"shown\">Only code</button>\n```\n",
            ))
            .unwrap();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![], false);
        assert!(
            view.response("shown").is_none(),
            "plain ecml blocks are code"
        );
        click(&ctx, &mut view, &mut state, "go");
        assert_eq!(state.count, 1);

        let error = builder()
            .load_markdown(page(
                "<text id=\"a\">x</text>\n\n```ecml preview\n<text id=\"a\">y</text>\n```\n",
            ))
            .err()
            .unwrap();
        assert_eq!((error.line, error.column), (4, 7), "{error}");
    }

    #[test]
    fn errors_point_into_the_markdown_file() {
        let error = builder()
            .load_markdown(page(
                "# Title\n\nSome text.\n\n<layout>\n  <buton />\n</layout>\n",
            ))
            .err()
            .unwrap();
        assert_eq!(
            (error.file.as_str(), error.line, error.column),
            ("docs/page.md", 6, 3),
            "{error}"
        );
        let error = builder()
            .load_markdown(page("Text.\n\n```rust file=missing.rs\n```\n"))
            .err()
            .unwrap();
        assert_eq!(error.line, 3, "{error}");
        assert!(error.message.contains("docs/missing.rs"), "{error}");
        let error = builder()
            .load_markdown(page("---\nimport Demo from \"demo.ecml\"\n---\n"))
            .err()
            .unwrap();
        assert_eq!((error.line, error.column), (2, 18), "{error}");
    }

    #[test]
    fn files_are_included_relative_to_the_markdown_file() {
        let source = page("```rust file=../src/lib.rs\n```\n")
            .with_import("src/lib.rs", "pub fn answer() -> i32 { 42 }\n");
        assert!(builder().load_markdown(source).is_ok());
    }

    #[test]
    fn replace_reads_markdown_again() {
        let ctx = light_ctx();
        let mut view = builder()
            .load_markdown(page("<button id=\"old\">Old</button>\n"))
            .unwrap();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![], false);
        view.replace("# New\n\n<button id=\"new\">New</button>\n");
        frame(&ctx, &mut view, &mut state, vec![], false);
        assert!(view.response("new").is_some(), "{:?}", view.last_error());
        assert!(view.response("old").is_none());
    }

    const HEADING: &str = "import type { Heading } from \"egui_component/markdown.ecml\"\ndefine Props { ..Heading }\ndefine Slots { default, }\n<layout>\n  <text>h{{ level }} #{{ slug }}</text>\n  <slot />\n</layout>";

    #[test]
    fn mapped_elements_get_their_props_and_content() {
        let ctx = light_ctx();
        let mut view = builder()
            .markdown_element(ElementKind::Heading, Source::inline("h2.ecml", HEADING))
            .markdown_element(
                ElementKind::BlockQuote,
                Source::inline(
                    "quote.ecml",
                    "import type { BlockQuote } from \"egui_component/markdown.ecml\"\nimport type { Alert } from \"egui_component\"\ndefine Props { ..BlockQuote }\ndefine Slots { default, }\n<card>\n  <text e-if=\"kind == Alert::Tip\">tip</text>\n  <text e-else-if=\"kind == none\">quote</text>\n  <slot />\n</card>",
                ),
            )
            .load_markdown(page(
                "# Title\n\n## Getting started\n\n> [!TIP]\n> Press it:\n>\n> More text.\n\n> Plain.\n",
            ))
            .unwrap();
        let mut state = State::default();
        let shown = texts(&output(&ctx, &mut view, &mut state, vec![]));
        for text in [
            "h1 #title",
            "Title",
            "h2 #getting-started",
            "Getting started",
            "tip",
            "Press it:",
            "More text.",
            "quote",
            "Plain.",
        ] {
            assert!(shown.iter().any(|t| t == text), "{text:?} in {shown:?}");
        }
    }

    const ITEM: &str = "define Props { task: Option<bool>, }\ndefine Slots { default, }\n<layout main_dir=\"left_to_right\">\n  <text e-if=\"task == true\">done</text>\n  <text e-else-if=\"task == false\">todo</text>\n  <slot />\n</layout>";

    #[test]
    fn markdown_elements_map_dynamic_content() {
        let ctx = light_ctx();
        let mut view = builder()
            .markdown_element(ElementKind::Heading, Source::inline("h2.ecml", HEADING))
            .markdown_element(ElementKind::Item, Source::inline("li.ecml", ITEM))
            .markdown_element(
                ElementKind::List,
                Source::inline(
                    "ul.ecml",
                    "define Slots { default, }\n<layout>\n  <slot />\n  <text>end of list</text>\n</layout>",
                ),
            )
            .load(Source::inline(
                "page.ecml",
                "<layout>\n  <markdown>{{ name }}</markdown>\n</layout>",
            ))
            .unwrap();
        let mut state = State {
            name: "## Getting started\n\n- [x] shipped\n- [ ] next\n  - plain\n".into(),
            ..Default::default()
        };
        let shown = texts(&output(&ctx, &mut view, &mut state, vec![]));
        for text in [
            "h2 #getting-started",
            "Getting started",
            "done",
            "shipped",
            "todo",
            "next",
            "plain",
            "end of list",
        ] {
            assert!(shown.iter().any(|t| t == text), "{text:?} in {shown:?}");
        }
        assert_eq!(
            shown.iter().filter(|t| *t == "end of list").count(),
            2,
            "the nested list is mapped too: {shown:?}"
        );
        state.name = "## Next steps".into();
        let shown = texts(&output(&ctx, &mut view, &mut state, vec![]));
        assert!(shown.iter().any(|t| t == "h2 #next-steps"), "{shown:?}");
        assert!(!shown.iter().any(|t| t == "done"), "{shown:?}");
    }

    #[test]
    fn markdown_elements_map_static_content() {
        let ctx = light_ctx();
        let mut view = builder()
            .markdown_element(ElementKind::Heading, Source::inline("h2.ecml", HEADING))
            .load(Source::inline(
                "page.ecml",
                "<markdown>\n  ## Fixed title\n\n  Text.\n</markdown>",
            ))
            .unwrap();
        let mut state = State::default();
        let shown = texts(&output(&ctx, &mut view, &mut state, vec![]));
        assert!(shown.iter().any(|t| t == "h2 #fixed-title"), "{shown:?}");
        assert!(shown.iter().any(|t| t == "Text."), "{shown:?}");
        // Mappings are checked for templates too, whether or not they draw Markdown.
        let error = builder()
            .markdown_element(
                ElementKind::Heading,
                Source::inline("h2.ecml", "define Props { level: String, }\n<text>x</text>"),
            )
            .load(Source::inline("page.ecml", "<text>no markdown</text>"))
            .err()
            .unwrap();
        assert!(error.message.contains("passes 'level' as u8"), "{error}");
    }

    #[test]
    fn mapped_props_follow_the_element_fields() {
        let list = "import type { List } from \"egui_component/markdown.ecml\"\ndefine Props { ..List }\ndefine Slots { default, }\n<layout>\n  <text e-if=\"ordered\">ordered from {{ start }}</text>\n  <text e-else>bullets</text>\n  <slot />\n</layout>";
        let quote = "import type { BlockQuote } from \"egui_component/markdown.ecml\"\nimport type { Alert } from \"egui_component\"\ndefine Props { ..BlockQuote }\ndefine Slots { default, }\n<layout>\n  <text e-if=\"kind == Alert::Warning\">warning</text>\n  <text e-else-if=\"kind == none\">quote</text>\n  <text e-else>alert</text>\n  <slot />\n</layout>";
        let heading = "import type { Heading } from \"egui_component/markdown.ecml\"\ndefine Props { ..Heading }\n<text e-if=\"level == 2\">section: {{ text }}</text>";
        let text = "## Steps\n\n3. three\n4. four\n\n- dot\n\n> [!WARNING]\n> Careful.\n\n> Plain.\n\n> [!NOTE]\n> Noted.\n";
        let expected = [
            "section: Steps",
            "ordered from 3",
            "three",
            "bullets",
            "dot",
            "warning",
            "Careful.",
            "quote",
            "Plain.",
            "alert",
            "Noted.",
        ];
        let mapped = || {
            builder()
                .markdown_element(ElementKind::List, Source::inline("list.ecml", list))
                .markdown_element(ElementKind::BlockQuote, Source::inline("quote.ecml", quote))
                .markdown_element(
                    ElementKind::Heading,
                    Source::inline("heading.ecml", heading),
                )
        };
        let ctx = light_ctx();
        // A Markdown root, whose props are known when it loads, and a `<markdown>` of
        // a value, whose props are read while it draws.
        let mut root = mapped().load_markdown(page(text)).unwrap();
        let mut dynamic = mapped()
            .load(Source::inline(
                "page.ecml",
                "<markdown>{{ name }}</markdown>",
            ))
            .unwrap();
        let mut state = State {
            name: text.into(),
            ..Default::default()
        };
        for view in [&mut root, &mut dynamic] {
            let shown = texts(&output(&ctx, view, &mut state, vec![]));
            let mut at = 0;
            for text in expected {
                let found = shown[at..].iter().position(|t| t == text);
                assert!(found.is_some(), "{text:?} after {at} in {shown:?}");
                at += found.unwrap() + 1;
            }
        }
    }

    #[test]
    fn ecml_inside_mapped_content_runs() {
        let ctx = light_ctx();
        let mut view = builder()
            .markdown_element(
                ElementKind::Item,
                Source::inline(
                    "li.ecml",
                    "define Props { task: Option<bool>, }\ndefine Slots { default, }\n<layout main_dir=\"left_to_right\">\n  <text>item</text>\n  <text e-if=\"task == true\">done</text>\n  <text e-else-if=\"task == false\">todo</text>\n  <slot />\n</layout>",
                ),
            )
            .load_markdown(page(
                "- [x] shipped\n- [ ] next\n- plain\n\n  <button id=\"go\" @click=\"increment\">Go</button>\n",
            ))
            .unwrap();
        let mut state = State::default();
        let shown = texts(&output(&ctx, &mut view, &mut state, vec![]));
        for text in ["done", "shipped", "todo", "next", "plain"] {
            assert!(shown.iter().any(|t| t == text), "{text:?} in {shown:?}");
        }
        click(&ctx, &mut view, &mut state, "go");
        assert_eq!(state.count, 1);
    }

    #[test]
    fn a_mapping_without_a_default_slot_drops_the_content() {
        let ctx = light_ctx();
        let mut view = builder()
            .markdown_element(
                ElementKind::CodeBlock,
                Source::inline(
                    "pre.ecml",
                    "define Props { lang: Option<String>, code: String, }\n<text>code: {{ code }}</text>",
                ),
            )
            .markdown_element(ElementKind::Heading, Source::inline("h1.ecml", "<text>Heading</text>"))
            .load_markdown(page("# Hidden\n\n```rust\nfn main() {}\n```\n"))
            .unwrap();
        let mut state = State::default();
        let shown = texts(&output(&ctx, &mut view, &mut state, vec![]));
        assert!(shown.iter().any(|t| t == "code: fn main() {}"), "{shown:?}");
        assert!(shown.iter().any(|t| t == "Heading"), "{shown:?}");
        assert!(!shown.iter().any(|t| t == "Hidden"), "{shown:?}");
    }

    #[test]
    fn mapped_components_import_files_next_to_them() {
        let ctx = light_ctx();
        let mut view = builder()
            .markdown_element(
                ElementKind::Heading,
                Source::inline(
                    "docs/map/h1.ecml",
                    "import Mark from \"./mark.ecml\"\ndefine Slots { default, }\n<layout>\n  <Mark />\n  <slot />\n</layout>",
                )
                .with_import("docs/map/mark.ecml", "<text>mark</text>"),
            )
            .load_markdown(page("# Title\n"))
            .unwrap();
        let mut state = State::default();
        let shown = texts(&output(&ctx, &mut view, &mut state, vec![]));
        assert!(shown.iter().any(|t| t == "mark"), "{shown:?}");
        assert!(shown.iter().any(|t| t == "Title"), "{shown:?}");
    }

    #[test]
    fn mappings_are_checked_against_the_element() {
        let load = |element: ElementKind, file: &str| {
            builder()
                .markdown_element(element, Source::inline("map.ecml", file))
                .load_markdown(page("# Hi\n"))
                .err()
                .unwrap()
        };
        let error = load(
            ElementKind::Heading,
            "define Props { level: i64, }\n<text />",
        );
        assert_eq!(
            (error.file.as_str(), error.line, error.column),
            ("map.ecml", 1, 16),
            "{error}"
        );
        assert!(error.message.contains("'level' as u8"), "{error}");
        let error = load(
            ElementKind::Heading,
            "define Props { lang: String, }\n<text />",
        );
        assert!(
            error
                .message
                .contains("level: u8, slug: String, text: String"),
            "{error}"
        );
        let error = load(ElementKind::Rule, "define Props { x: String, }\n<text />");
        assert!(error.message.contains("passes no props"), "{error}");
        let error = load(ElementKind::Html, "<text />");
        assert!(error.message.contains("raw HTML is not mapped"), "{error}");
        let error = load(
            ElementKind::List,
            "define Props { ordered: Option<bool>, }\n<text />",
        );
        assert!(error.message.contains("'ordered' as bool"), "{error}");
        let error = load(
            ElementKind::BlockQuote,
            "define Props { kind: Option<String>, }\n<text />",
        );
        assert!(error.message.contains("'kind' as Option<Alert>"), "{error}");
        let error = builder()
            .markdown_element(ElementKind::Paragraph, Source::inline("a.ecml", "<text />"))
            .markdown_element(ElementKind::Paragraph, Source::inline("b.ecml", "<text />"))
            .load_markdown(page("Hi\n"))
            .err()
            .unwrap();
        assert!(error.message.contains("registered twice"), "{error}");
        let error = builder()
            .markdown_element(ElementKind::Item, Source::inline("li.ecml", "<buton />"))
            .load_markdown(page("# Hi\n\n> - one\n"))
            .err()
            .unwrap();
        assert_eq!(error.file, "li.ecml", "{error}");
        assert!(
            error.message.contains("in <Item> at docs/page.md:3:3"),
            "{error}"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_watcher_reloads_markdown_and_included_files() {
        use std::{fs, time::Duration};
        let dir = std::env::temp_dir().join(format!("ecml-markdown-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let root = dir.join("page.md");
        fs::write(
            &root,
            "<text id=\"old\">old</text>\n\n```rust file=code.rs\n```\n",
        )
        .unwrap();
        fs::write(dir.join("code.rs"), "fn old() {}\n").unwrap();
        let mut view = builder().load_markdown(Source::file(&root)).unwrap();
        let ctx = light_ctx();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![], false);
        assert!(view.response("old").is_some());
        let mut reload = |check: &dyn Fn(&View<State>) -> bool| {
            for _ in 0..40 {
                std::thread::sleep(Duration::from_millis(50));
                frame(&ctx, &mut view, &mut state, vec![], false);
                if check(&view) {
                    return true;
                }
            }
            false
        };
        fs::write(
            &root,
            "<text id=\"new\">new</text>\n\n```rust file=code.rs\n```\n",
        )
        .unwrap();
        assert!(reload(&|v| v.response("new").is_some()));
        // The included file is watched too: removing it is an error, and the last
        // valid page stays.
        fs::remove_file(dir.join("code.rs")).unwrap();
        assert!(reload(&|v| v.last_error().is_some()));
        assert!(view.response("new").is_some());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_view_shows_its_document_and_follows_replacements() {
        let ctx = light_ctx();
        let mut view = builder()
            .load_markdown(page("---\ntitle: First\n---\n\n# One\n\n## Two\n"))
            .unwrap();
        let doc = view.markdown().unwrap();
        assert_eq!(doc.front_matter_value("title"), Some("First"));
        let slugs: Vec<_> = doc.headings().iter().map(|h| h.slug.as_str()).collect();
        assert_eq!(slugs, ["one", "two"]);
        view.replace("---\ntitle: Second\n---\n\n## Three\n");
        frame(&ctx, &mut view, &mut State::default(), vec![], false);
        let doc = view.markdown().unwrap();
        assert_eq!(doc.front_matter_value("title"), Some("Second"));
        assert_eq!(doc.headings()[0].slug, "three");
        assert!(super::view("<text>x</text>").markdown().is_none());
    }

    /// Clicks the first line of what `view` draws, then draws once more, and returns
    /// the clicked link after the click and after the next frame.
    fn click_first_line(mut view: View<State>) -> (Option<String>, Option<String>) {
        let ctx = light_ctx();
        let mut state = State::default();
        let mut origin = Pos2::ZERO;
        let mut reported = vec![];
        for pressed in [None, Some(true), Some(false), None] {
            let at = origin + egui::vec2(6.0, 8.0);
            let events = pressed.map_or(vec![], |pressed| {
                vec![
                    Event::PointerMoved(at),
                    Event::PointerButton {
                        pos: at,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ]
            });
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    origin = ui.cursor().min;
                    view.show(ui, &mut state);
                },
            )
            .drop_without_applying_deltas();
            reported.push(view.clicked_link().map(str::to_owned));
        }
        (reported[2].clone(), reported[3].clone())
    }

    #[test]
    fn clicked_links_are_reported_from_every_markdown_the_view_draws() {
        let options = crate::markdown::Options {
            open_urls: None,
            ..Default::default()
        };
        // The root file.
        let view = builder()
            .markdown_options(options)
            .load_markdown(page("[Go](./other.md) and more text\n"))
            .unwrap();
        assert_eq!(click_first_line(view), (Some("./other.md".into()), None));
        // A mapped element's content, drawn apart in its component's slot.
        let view = builder()
            .markdown_options(options)
            .markdown_element(
                ElementKind::BlockQuote,
                Source::inline(
                    "quote.ecml",
                    "define Slots { default }\n<layout><slot /></layout>",
                ),
            )
            .load_markdown(page("> [Quoted](./quoted.md) and more text\n"))
            .unwrap();
        assert_eq!(click_first_line(view), (Some("./quoted.md".into()), None));
        // A template's <markdown>.
        let view = builder()
            .markdown_options(options)
            .load(Source::inline(
                "test.ecml",
                "<markdown>[Inline](./inline.md) and more text</markdown>",
            ))
            .unwrap();
        assert_eq!(click_first_line(view), (Some("./inline.md".into()), None));
    }

    #[test]
    fn scroll_to_heading_scrolls_the_root_file() {
        let mut text = String::new();
        for i in 0..40 {
            text.push_str(&format!("Paragraph {i}.\n\n"));
        }
        text.push_str("## Target\n");
        let mut view = builder().load_markdown(page(&text)).unwrap();
        let ctx = light_ctx();
        let mut state = State::default();
        let mut offset = 0.0;
        let mut draw = |view: &mut View<State>| {
            // Time moves on, so the animated scroll finishes.
            let input = RawInput {
                time: Some(ctx.cumulative_frame_nr() as f64 * 0.5),
                ..Default::default()
            };
            let output = ctx.run_ui(input, |ui| {
                let out = egui::ScrollArea::vertical()
                    .max_height(200.0)
                    .show(ui, |ui| view.show(ui, &mut state));
                offset = out.state.clamped_offset().y;
            });
            output.drop_without_applying_deltas();
            offset
        };
        assert_eq!(draw(&mut view), 0.0);
        view.scroll_to_heading(&ctx, "target");
        for _ in 0..3 {
            draw(&mut view);
        }
        let scrolled = draw(&mut view);
        assert!(scrolled > 100.0, "scrolled down to the heading: {scrolled}");
    }

    #[test]
    fn sources_gives_each_file_of_a_folder() {
        let sources = crate::ecml::sources!("src/ecml/test_sources");
        assert_eq!(sources.paths(), ["en/page.md", "shared/demo.ecml"]);
        assert!(sources.get("en/missing.md").is_none());
        assert!(
            sources.get("shared/state.rs").is_none(),
            "only .ecml and .md"
        );
        assert!(sources.get("../tests.rs").is_none());
        let ctx = light_ctx();
        let mut view = builder()
            .load_markdown(sources.get("./en/page.md").unwrap())
            .unwrap();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![], false);
        click(&ctx, &mut view, &mut state, "demo");
        assert_eq!(state.count, 1);
    }

    #[test]
    fn embedded_sources_carry_what_each_file_needs() {
        // What `ecml::sources!` writes in release and Web builds.
        let sources = crate::ecml::Sources::embedded(
            "docs",
            &[
                (
                    "docs/en/page.md",
                    "---\nimport Demo from \"../demo.ecml\"\n---\n\n<Demo id=\"demo\" />\n",
                ),
                (
                    "docs/demo.ecml",
                    "<button id=\"inner\" @click=\"increment\">Go</button>",
                ),
            ],
            &[("demo.ecml", &[1]), ("en/page.md", &[0, 1])],
        );
        assert_eq!(sources.paths(), ["demo.ecml", "en/page.md"]);
        assert!(sources.get("en/other.md").is_none());
        let ctx = light_ctx();
        let mut view = builder()
            .load_markdown(sources.get("en/page.md").unwrap())
            .unwrap();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![], false);
        click(&ctx, &mut view, &mut state, "demo");
        assert_eq!(state.count, 1);
    }
}

/// Comparisons, `unwrap_or` and `Option<bool>`.
mod expressions {
    use super::*;

    #[derive(Default)]
    struct Exp {
        name: String,
        count: i32,
        width: f32,
        label: Option<String>,
        limit: Option<i32>,
        flag: Option<bool>,
        on: bool,
        big: u64,
        maybe_big: Option<u64>,
        seen: std::cell::RefCell<Vec<String>>,
    }
    fn exp_builder() -> Builder<Exp> {
        View::<Exp>::builder()
            .bind("name", |s| s.name.clone())
            .bind("count", |s| s.count)
            .bind("width", |s| s.width)
            .bind("label", |s| s.label.clone())
            .bind("limit", |s| s.limit)
            .bind("flag", |s| s.flag)
            .bind("on", |s| s.on)
            .bind("big", |s| s.big)
            .bind("maybe_big", |s| s.maybe_big)
    }
    fn load(template: &str) -> Result<View<Exp>, Error> {
        exp_builder().load(Source::inline("exp.ecml", template))
    }
    fn shown(template: &str, state: &mut Exp) -> Vec<String> {
        let ctx = light_ctx();
        let mut view = load(template).unwrap_or_else(|e| panic!("{e}"));
        texts(&output(&ctx, &mut view, state, vec![]))
    }
    fn error(template: &str) -> String {
        match load(template) {
            Ok(_) => panic!("{template} loads"),
            Err(e) => e.message,
        }
    }

    #[test]
    fn comparisons_test_values_of_one_type() {
        let template = r#"<layout>
  <text e-if="name == 'ada'">eq</text>
  <text e-if="name != 'ada'">ne</text>
  <text e-if="count > 2 && count <= 5">mid</text>
  <text e-if="10 > count">small</text>
  <text e-if="name < 'b'">early</text>
  <text e-if="!(name == 'x') || on" >never</text>
</layout>"#;
        assert!(error(template).contains("no parentheses"));
        let template = template.replace(r#"  <text e-if="!(name == 'x') || on" >never</text>"#, "");
        let mut state = Exp {
            name: "ada".into(),
            count: 3,
            ..Default::default()
        };
        assert_eq!(
            shown(&template, &mut state),
            ["eq", "mid", "small", "early"]
        );
        state.name = "bob".into();
        state.count = 6;
        assert_eq!(shown(&template, &mut state), ["ne", "small"]);
        state.count = 10;
        assert_eq!(shown(&template, &mut state), ["ne"]);
    }

    #[test]
    fn quotes_may_hold_operators_and_negation_wraps_a_comparison() {
        let mut state = Exp {
            name: "a || b ? c".into(),
            ..Default::default()
        };
        let template = r#"<layout>
  <text e-if="name == 'a || b ? c' && !on">quoted</text>
  <text :color="name == 'x ? y' ? $theme.colors.red.l5 : $theme.colors.gray.l9">color</text>
  <text>{{ label.unwrap_or('it''s: none') }}</text>
</layout>"#;
        let message = error(template);
        assert!(
            message.contains("unwrap_or"),
            "doubled quotes are not an escape: {message}"
        );
        let template = template.replace("'it''s: none'", r"'it\'s ? none'");
        assert_eq!(
            shown(&template, &mut state),
            ["quoted", "color", "it's ? none"]
        );
    }

    #[test]
    fn options_compare_with_none_and_values() {
        let template = r#"<layout>
  <text e-if="label == none">no label</text>
  <text e-if="label == 'hi'">hi</text>
  <text e-if="'hi' != label">not hi</text>
  <text e-if="flag == true">yes</text>
  <text e-if="flag == false">no</text>
  <text e-if="flag != none">set</text>
  <text e-if="limit.unwrap_or(0) < 3">under</text>
  <text e-if="flag.unwrap_or(true)">default true</text>
</layout>"#;
        let mut state = Exp::default();
        assert_eq!(
            shown(template, &mut state),
            ["no label", "not hi", "under", "default true"]
        );
        state.label = Some("hi".into());
        state.flag = Some(false);
        state.limit = Some(5);
        assert_eq!(shown(template, &mut state), ["hi", "no", "set"]);
        state.flag = Some(true);
        assert_eq!(
            shown(template, &mut state),
            ["hi", "yes", "set", "default true"]
        );
    }

    #[test]
    fn unwrap_or_gives_options_a_value() {
        let template = r#"<layout>
  <text>{{ label.unwrap_or('untitled') }} / {{ limit.unwrap_or(-1) }}</text>
  <button :aria_label="label.unwrap_or('none')">{{ flag.unwrap_or(false) }}</button>
</layout>"#;
        let mut state = Exp::default();
        assert_eq!(shown(template, &mut state), ["untitled / -1", "false"]);
        state.label = Some("Notes".into());
        state.limit = Some(4);
        state.flag = Some(true);
        assert_eq!(shown(template, &mut state), ["Notes / 4", "true"]);
        // Numeric attributes take it too.
        assert!(load(r#"<layout :item_spacing.x="limit.unwrap_or(4)" />"#).is_err());
        let ctx = light_ctx();
        let mut view = exp_builder()
            .bind("gap", |s: &Exp| (s.count > 0).then_some(s.width))
            .load(Source::inline(
                "exp.ecml",
                r#"<layout :item_spacing.x="gap.unwrap_or(4.0)"><text>a</text></layout>"#,
            ))
            .unwrap_or_else(|e| panic!("{e}"));
        let mut state = Exp::default();
        output(&ctx, &mut view, &mut state, vec![]);
        assert!(view.last_error().is_none());
    }

    #[test]
    fn mistakes_name_the_rule() {
        let cases = [
            (
                r#"<text e-if="name == 3">x</text>"#,
                "cannot compare name, a String, with the number 3",
            ),
            (
                r#"<text e-if="name == count">x</text>"#,
                "cannot compare String with i32",
            ),
            (r#"<text e-if="count < 1 < 2">x</text>"#, "do not chain"),
            (r#"<text e-if="name = 'a'">x</text>"#, "compare with =="),
            (r#"<text e-if="!name == 'a'">x</text>"#, "write name != 'a'"),
            (r#"<text e-if="'a' == 'b'">x</text>"#, "two literals"),
            (r#"<text e-if="count == none">x</text>"#, "never none"),
            (r#"<text e-if="limit < 3">x</text>"#, "limit.unwrap_or(0)"),
            (r#"<text e-if="label > none">x</text>"#, "no order"),
            (r#"<text e-if="count > none">x</text>"#, "never none"),
            (r#"<text e-if="on < true">x</text>"#, "bools have no order"),
            (r#"<text e-if="flag">x</text>"#, "flag == true"),
            (r#"<text e-if="count == 300_u8">x</text>"#, "i32"),
            (r#"<text>{{ name.unwrap_or('x') }}</text>"#, "not an Option"),
            (
                r#"<text>{{ label.len() }}</text>"#,
                "one method is unwrap_or",
            ),
            (r#"<text>{{ label.unwrap_or(3) }}</text>"#, "unwrap_or"),
            (r#"<text>{{ label.unwrap_or(name) }}</text>"#, "Rust getter"),
            (r#"<text>{{ label }}</text>"#, "Option<String>"),
        ];
        for (template, expected) in cases {
            let message = error(template);
            assert!(message.contains(expected), "{template}: {message}");
        }
    }

    #[test]
    fn rust_widgets_take_option_bool_names_and_none() {
        let ctx = light_ctx();
        let mut view = exp_builder()
            .widget("w", |w| {
                w.prop::<Option<bool>>("maybe").show(|ui, cx| {
                    let seen = format!("{:?}", cx.prop::<Option<bool>>("maybe"));
                    cx.state().seen.borrow_mut().push(seen);
                    ui.label("w")
                })
            })
            .load(Source::inline(
                "exp.ecml",
                r#"<layout><x-w :maybe="flag" /><x-w :maybe="none" /><x-w :maybe="on && count > 0" /></layout>"#,
            ))
            .unwrap_or_else(|e| panic!("{e}"));
        let mut state = Exp {
            flag: Some(false),
            on: true,
            count: 1,
            ..Default::default()
        };
        output(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(*state.seen.borrow(), ["Some(false)", "None", "Some(true)"]);
    }

    #[test]
    fn u64_is_a_value_type() {
        let component = r#"define Props { n: u64 = 3, }
<text>n={{ n }}</text>"#;
        let root = r#"import Item from "./item.ecml"
<layout>
  <text>{{ big }}</text>
  <text e-if="big > 10 && big != 5u64">large</text>
  <text>{{ maybe_big.unwrap_or(7) }}</text>
  <text e-if="maybe_big == none">unset</text>
  <Item />
  <Item n="18446744073709551615" />
  <Item :n="big" />
  <x-w :n="big" />
</layout>"#;
        let ctx = light_ctx();
        let mut view = exp_builder()
            .widget("w", |w| {
                w.prop::<u64>("n").show(|ui, cx| {
                    let n = cx.prop::<u64>("n");
                    cx.state().seen.borrow_mut().push(n.to_string());
                    ui.label("w")
                })
            })
            .load(Source::inline("exp.ecml", root).with_import("item.ecml", component))
            .unwrap_or_else(|e| panic!("{e}"));
        let mut state = Exp {
            big: u64::MAX,
            ..Default::default()
        };
        let out = output(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(
            texts(&out),
            [
                "18446744073709551615",
                "large",
                "7",
                "unset",
                "n=3",
                "n=18446744073709551615",
                "n=18446744073709551615",
                "w",
            ]
        );
        assert_eq!(*state.seen.borrow(), ["18446744073709551615"]);

        let message = error(r#"<text e-if="big == -1">x</text>"#);
        assert!(message.contains("u64"), "{message}");
        let message = error(r#"<text e-if="big == count">x</text>"#);
        assert!(
            message.contains("u64") && message.contains("i32"),
            "{message}"
        );
        let message = error(r#"<text e-if="big == 1_i64">x</text>"#);
        assert!(message.contains("i64"), "{message}");
    }

    #[test]
    fn option_bool_props_keep_none_apart_from_false() {
        let component = r#"define Props { task: Option<bool>, }
<layout>
  <text e-if="task == none">plain</text>
  <text e-else-if="task == true">done</text>
  <text e-else>todo</text>
</layout>"#;
        let root = r#"import Item from "./item.ecml"
<layout>
  <Item />
  <Item :task="none" />
  <Item task />
  <Item task="false" />
  <Item :task="flag" />
  <Item :task="on && count > 1" />
</layout>"#;
        let ctx = light_ctx();
        let mut view = exp_builder()
            .load(Source::inline("exp.ecml", root).with_import("item.ecml", component))
            .unwrap_or_else(|e| panic!("{e}"));
        let mut state = Exp {
            on: true,
            count: 2,
            flag: Some(false),
            ..Default::default()
        };
        let out = output(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(
            texts(&out),
            ["plain", "plain", "done", "todo", "todo", "done"]
        );
        state.flag = None;
        let out = output(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(texts(&out)[4], "plain");

        let bare = exp_builder().load(Source::inline("exp.ecml", root).with_import(
            "item.ecml",
            "define Props { task: Option<bool>, }\n<text e-if=\"task\">x</text>",
        ));
        let message = bare.err().unwrap().message;
        assert!(message.contains("task == true"), "{message}");
    }

    #[test]
    fn backslashes_escape_interpolation() {
        let mut state = Exp {
            name: "ada".into(),
            ..Default::default()
        };
        let template = r#"<layout>
  <text>\{{ name }}</text>
  <text>\\{{ name }}</text>
  <text>\\\{{ name }}</text>
  <text>a\b {{ name }}</text>
</layout>"#;
        assert_eq!(
            shown(template, &mut state),
            ["{{ name }}", r"\ada", r"\{{ name }}", r"a\b ada"]
        );
    }

    #[test]
    fn e_pre_keeps_text_content_as_written() {
        let mut state = Exp {
            name: "ada".into(),
            ..Default::default()
        };
        let template = r#"<layout>
  <text e-pre>{{ name }} \{{ name }} \\</text>
  <text e-pre e-if="on">hidden</text>
  <button e-pre :aria_label="name">{{ x }}</button>
</layout>"#;
        assert_eq!(
            shown(template, &mut state),
            [r"{{ name }} \{{ name }} \\", "{{ x }}"]
        );
        let message = error("<layout e-pre><text>x</text></layout>");
        assert!(message.contains("e-pre keeps text content"), "{message}");
        let message = error(r#"<text e-pre="true">x</text>"#);
        assert!(message.contains("e-pre takes no value"), "{message}");
    }

    #[cfg(feature = "markdown")]
    fn joined(template: &str, state: &mut Exp) -> String {
        shown(template, state).join("|")
    }

    #[cfg(feature = "markdown")]
    #[test]
    fn markdown_reads_its_content_raw_and_dedented() {
        let mut state = Exp::default();
        let template = "<layout>\n  <markdown>\n    # Title\n\n    A <b>bold</b> plain line.\n\n    ```\n      inner\n    ```\n  </markdown>\n</layout>";
        let text = joined(template, &mut state);
        assert!(text.contains("Title"), "{text}");
        assert!(text.contains("<b>"), "HTML stays Markdown's: {text}");
        assert!(text.contains("  inner"), "the shared indent goes: {text}");
        assert!(!text.contains("```"), "the fence is a fence: {text}");
    }

    #[cfg(feature = "markdown")]
    #[test]
    fn markdown_interpolates_markdown_and_reparses_on_change() {
        let ctx = light_ctx();
        let mut view = load("<markdown>Hi {{ name }}, \\{{ kept }}</markdown>").unwrap();
        let mut state = Exp {
            name: "**ada**".into(),
            ..Default::default()
        };
        let text = texts(&output(&ctx, &mut view, &mut state, vec![])).join("|");
        assert!(text.contains("Hi ada, {{ kept }}"), "{text}");
        state.name = "`bob`".into();
        let text = texts(&output(&ctx, &mut view, &mut state, vec![])).join("|");
        assert!(text.contains("bob") && !text.contains('`'), "{text}");
        // A document Markdown cannot parse shows as written.
        state.name = "---\nnot a pair\n---".into();
        let text = texts(&output(&ctx, &mut view, &mut state, vec![])).join("|");
        assert!(text.contains("not a pair"), "{text}");
        assert!(text.contains("---"), "{text}");
    }

    #[cfg(feature = "markdown")]
    #[test]
    fn markdown_errors_point_into_the_template() {
        let error = load("<layout>\n  <markdown>\n    Text.\n\n    ```rust file=x.rs\n    ```\n  </markdown>\n</layout>")
            .err()
            .unwrap();
        assert_eq!((error.line, error.column), (5, 5), "{error}");
        assert!(error.message.contains("shows no files"), "{error}");
        let message = error_of("<markdown>x</markdown");
        assert!(message.contains("expected </markdown>"), "{message}");
        let message = error_of("<markdown>x");
        assert!(message.contains("missing </markdown>"), "{message}");
    }

    #[cfg(feature = "markdown")]
    fn error_of(template: &str) -> String {
        error(template)
    }
}

/// Rust enums: `#[derive(ecml::Enum)]`, `enum_type`, variants, comparisons and props.
mod enums {
    use super::*;
    use crate::ecml::{BindingValue, Enum, Value, ValueKind};

    #[derive(Clone, Copy, Debug, Default, PartialEq, crate::ecml::Enum)]
    enum Status {
        #[default]
        Draft,
        Published,
        Archived,
    }
    #[derive(Clone, Copy, Debug, PartialEq, crate::ecml::Enum)]
    enum Side {
        Left,
        Right,
    }

    #[derive(Default)]
    struct Post {
        status: Status,
        next: Option<Status>,
        seen: std::cell::RefCell<Vec<String>>,
    }
    fn post_builder() -> Builder<Post> {
        View::<Post>::builder()
            .enum_type::<Status>()
            .enum_type::<Side>()
            .model("status", |s| s.status, |s, v| s.status = v)
            .bind("next", |s| s.next)
            .on("publish", |s| s.status = Status::Published)
            .widget("w", |w| {
                w.prop::<Status>("status")
                    .prop::<Option<Side>>("side")
                    .show(|ui, cx| {
                        let status = cx.prop::<Status>("status");
                        let side = cx.prop::<Option<Side>>("side");
                        cx.state()
                            .seen
                            .borrow_mut()
                            .push(format!("{status:?} {side:?}"));
                        ui.label("w")
                    })
            })
    }
    fn error(template: &str) -> String {
        match post_builder().load(Source::inline("post.ecml", template)) {
            Ok(_) => panic!("{template} loads"),
            Err(e) => e.message,
        }
    }

    #[test]
    fn derive_describes_the_enum() {
        assert_eq!(Status::INFO.name(), "Status");
        assert_eq!(Status::INFO.variants(), ["Draft", "Published", "Archived"]);
        assert_eq!(Status::Archived.variant(), 2);
        assert_eq!(Status::from_variant(1), Status::Published);
        assert_eq!(Status::KIND, ValueKind::Enum(Status::INFO));
        assert_eq!(Status::Archived.into_value(), Value::Enum(Status::INFO, 2));
        assert_eq!(Value::Enum(Status::INFO, 2).to_string(), "Status::Archived");
        assert_eq!(
            Status::from_value(Value::Enum(Status::INFO, 0)),
            Status::Draft
        );
        assert_eq!(<Option<Status>>::from_value(Value::None), None::<Status>);
        assert_ne!(ValueKind::Enum(Status::INFO), ValueKind::Enum(Side::INFO));
    }

    #[test]
    fn variants_compare_and_pass_as_props() {
        let component = r#"define Props { status: Status = Status::Draft, side: Option<Side>, }
<layout>
  <text e-if="status == Status::Published">live</text>
  <text e-else>not live</text>
  <text e-if="side == none">no side</text>
  <text e-else-if="side == Side::Left">left</text>
  <text e-else>right</text>
</layout>"#;
        let root = r#"import Item from "./item.ecml"
<layout>
  <text e-if="status != Status::Archived">kept</text>
  <text e-if="next == none">no next</text>
  <text e-if="next.unwrap_or(Status::Draft) == Status::Draft">next is a draft</text>
  <Item />
  <Item status="Status::Published" side="Side::Left" />
  <Item :status="status" :side="Side::Right" />
  <x-w status="Status::Archived" />
  <x-w :status="status" :side="Side::Left" />
  <button @click="publish">publish</button>
</layout>"#;
        let ctx = light_ctx();
        let mut view = post_builder()
            .load(Source::inline("post.ecml", root).with_import("item.ecml", component))
            .unwrap_or_else(|e| panic!("{e}"));
        let mut state = Post::default();
        let out = output(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(
            texts(&out),
            [
                "kept",
                "no next",
                "next is a draft",
                "not live",
                "no side",
                "live",
                "left",
                "not live",
                "right",
                "w",
                "w",
                "publish",
            ]
        );
        assert_eq!(*state.seen.borrow(), ["Archived None", "Draft Some(Left)"]);

        state.status = Status::Published;
        state.next = Some(Status::Archived);
        state.seen.borrow_mut().clear();
        let out = output(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(
            texts(&out),
            [
                "kept", "not live", "no side", "live", "left", "live", "right", "w", "w",
                "publish",
            ]
        );
        assert_eq!(
            *state.seen.borrow(),
            ["Archived None", "Published Some(Left)"]
        );
    }

    #[test]
    fn widget_models_and_packages_take_enums() {
        let ctx = light_ctx();
        let mut view = View::<Post>::builder()
            .enum_type::<Status>()
            .model("status", |s| s.status, |s, v| s.status = v)
            .widget("next", |w| {
                w.model::<Status>("status").show(|ui, cx| {
                    let response = ui.button("next");
                    if response.clicked() {
                        let index = (cx.prop::<Status>("status").variant() + 1) % 3;
                        cx.set("status", Status::from_variant(index));
                    }
                    response
                })
            })
            .load(Source::inline(
                "post.ecml",
                r#"<x-next id="n" :status="status" />"#,
            ))
            .unwrap_or_else(|e| panic!("{e}"));
        let mut state = Post::default();
        output(&ctx, &mut view, &mut state, vec![]);
        let center = view.response("n").expect("drawn").rect.center();
        click_at(&ctx, &mut view, &mut state, center);
        assert_eq!(state.status, Status::Published);

        // A package sees its own enums, not the application's.
        let package = |register: bool| {
            let package = crate::ecml::Package::inline("egcpkg_badge").with_file(
                "badge.ecml",
                "define Props { side: Side = Side::Left, }\n<text e-if=\"side == Side::Left\">left</text>",
            );
            if register {
                package.enum_type::<Side>()
            } else {
                package
            }
        };
        let root = r#"import Badge from "egcpkg_badge/badge.ecml"
<Badge />"#;
        let mut view = post_builder()
            .package(package(true))
            .load(Source::inline("post.ecml", root))
            .unwrap_or_else(|e| panic!("{e}"));
        let out = output(&ctx, &mut view, &mut Post::default(), vec![]);
        assert_eq!(texts(&out), ["left"]);
        // The application binds an enum a registered package exports without
        // registering it, and its files still do not see the name.
        let mut view = View::<Post>::builder()
            .package(package(true))
            .bind("side", |_| Side::Right)
            .load(Source::inline("post.ecml", root))
            .unwrap_or_else(|e| panic!("{e}"));
        let out = output(&ctx, &mut view, &mut Post::default(), vec![]);
        assert_eq!(texts(&out), ["left"]);
        let message = View::<Post>::builder()
            .package(package(true))
            .bind("side", |_| Side::Right)
            .load(Source::inline(
                "post.ecml",
                r#"<text e-if="side == Side::Left">x</text>"#,
            ))
            .err()
            .map(|e| e.message)
            .unwrap_or_default();
        assert!(message.contains("unknown enum 'Side'"), "{message}");
        let message = View::<Post>::builder()
            .package(package(false))
            .bind("side", |_| Side::Right)
            .load(Source::inline("post.ecml", "<text>x</text>"))
            .err()
            .map(|e| e.message)
            .unwrap_or_default();
        assert!(message.contains("nor a package exports"), "{message}");
        let message = post_builder()
            .package(package(false))
            .load(Source::inline("post.ecml", root))
            .err()
            .map(|e| e.message)
            .unwrap_or_default();
        assert!(message.contains("unknown type 'Side'"), "{message}");
    }

    #[test]
    fn enum_mistakes_are_load_errors() {
        let message = error(r#"<text e-if="status == Status::Pending">x</text>"#);
        assert!(
            message.contains("no variant 'Pending'")
                && message.contains("Draft, Published, Archived"),
            "{message}"
        );
        let message = error(r#"<text e-if="status == Side::Left">x</text>"#);
        assert!(
            message.contains("Status") && message.contains("Side"),
            "{message}"
        );
        let message = error(r#"<text>{{ status }}</text>"#);
        assert!(message.contains("cannot be shown as text"), "{message}");
        let message = error(r#"<text>{{ Status::Draft }}</text>"#);
        assert!(message.contains("cannot be shown as text"), "{message}");
        let message = error(r#"<text e-if="status < Status::Archived">x</text>"#);
        assert!(message.contains("no order"), "{message}");
        let message = error(r#"<text e-if="status == Mood::Happy">x</text>"#);
        assert!(message.contains("enum_type::<Mood>()"), "{message}");
        let message = error(r#"<text e-if="status == 1">x</text>"#);
        assert!(message.contains("number"), "{message}");
        let message = error(r#"<x-w status="Published" />"#);
        assert!(message.contains("Status::Draft"), "{message}");
        let message = error(r#"<x-w :status="Side::Left" />"#);
        assert!(
            message.contains("Side") && message.contains("Status"),
            "{message}"
        );

        let item = |props: &str| {
            post_builder()
                .load(
                    Source::inline(
                        "post.ecml",
                        r#"import Item from "./item.ecml"
<Item />"#,
                    )
                    .with_import(
                        "item.ecml",
                        format!("define Props {{ {props} }}\n<text>x</text>"),
                    ),
                )
                .err()
                .map(|e| e.message)
                .unwrap_or_default()
        };
        let message = item("mood: Mood,");
        assert!(message.contains("unknown type 'Mood'"), "{message}");
        let message = item("status: Status = Draft,");
        assert!(message.contains("Status::Draft"), "{message}");
        let message = item("status: Status = Side::Left,");
        assert!(message.contains("not a Status"), "{message}");

        // Every enum a registration uses is registered.
        let message = View::<Post>::builder()
            .bind("status", |s| s.status)
            .load(Source::inline("post.ecml", "<text>x</text>"))
            .err()
            .map(|e| e.message)
            .unwrap_or_default();
        assert!(
            message.contains("binding 'status'") && message.contains(".enum_type::<Status>()"),
            "{message}"
        );
        let message = View::<Post>::builder()
            .enum_type::<Status>()
            .enum_type::<Status>()
            .load(Source::inline("post.ecml", "<text>x</text>"))
            .err()
            .map(|e| e.message)
            .unwrap_or_default();
        assert!(message.contains("registered twice"), "{message}");
    }
}

/// Type files: `define type`, `import type` and `..` spreads, and package exports.
mod types {
    use super::*;
    use crate::ecml::Package;

    #[derive(Clone, Copy, Debug, Default, PartialEq, crate::ecml::Enum)]
    enum Tone {
        #[default]
        Neutral,
        Warning,
        Danger,
    }
    #[derive(Clone, Copy, Debug, PartialEq, crate::ecml::Enum)]
    enum Size {
        Small,
        Large,
    }

    #[derive(Default)]
    struct App {
        level: Tone,
    }

    const TYPES: &str = r#"<!-- the badge's props -->
define type Labelled {
  label: String,
}
define type BadgeProps {
  ..Labelled,
  tone: Tone = Tone::Neutral,
  count: u64 = 0,
}"#;
    const BADGE: &str = r#"import type { BadgeProps } from "./types.ecml"
define Props { ..BadgeProps }
<layout>
  <text>{{ label }} {{ count }}</text>
  <text e-if="tone == Tone::Danger">danger</text>
</layout>"#;
    fn badge() -> Package<App> {
        Package::inline("egcpkg_badge")
            .enum_type::<Tone>()
            .enum_type::<Size>()
            .with_file("types.ecml", TYPES)
            .with_file("badge.ecml", BADGE)
    }
    fn builder() -> Builder<App> {
        View::<App>::builder()
            .package(badge())
            .bind("level", |s| s.level)
    }
    fn load(root: &str, files: &[(&str, &str)]) -> Result<View<App>, Error> {
        let mut source = Source::inline("app.ecml", root);
        for (name, text) in files {
            source = source.with_import(*name, *text);
        }
        builder().load(source)
    }
    fn error(root: &str, files: &[(&str, &str)]) -> String {
        match load(root, files) {
            Ok(_) => panic!("{root} loads"),
            Err(e) => format!("{}:{}: {}", e.file, e.line, e.message),
        }
    }

    #[test]
    fn spreads_bring_types_resolved_where_they_are_defined() {
        // The application's component spreads the package's props: `tone` is a Tone
        // without an import, and naming `Tone` takes one, here renamed.
        let wrapper = r#"import Badge from "egcpkg_badge/badge.ecml"
import type { BadgeProps } from "egcpkg_badge/types.ecml"
import type {
  Tone as BadgeTone,
} from "egcpkg_badge"
define Props { ..BadgeProps, loud: bool = false, }
<layout>
  <Badge :tone="tone" :label="label" :count="count" />
  <text e-if="loud || tone == BadgeTone::Warning">!</text>
</layout>"#;
        let root = r#"import Wrapper from "./wrapper.ecml"
import Badge from "egcpkg_badge/badge.ecml"
import type { Tone } from "egcpkg_badge"
<layout>
  <Wrapper label="a" />
  <Wrapper label="b" tone="Tone::Warning" count="3" />
  <Wrapper label="c" :tone="level" loud />
  <Badge label="d" tone="Tone::Danger" />
</layout>"#;
        let ctx = light_ctx();
        let mut view = load(root, &[("wrapper.ecml", wrapper)]).unwrap_or_else(|e| panic!("{e}"));
        let mut state = App {
            level: Tone::Danger,
        };
        let out = output(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(
            texts(&out),
            ["a 0", "b 3", "!", "c 0", "danger", "!", "d 0", "danger"]
        );
    }

    #[test]
    fn built_in_alert_is_imported_from_egui_component() {
        if !cfg!(feature = "markdown") {
            return;
        }
        let item = r#"import type { Alert } from "egui_component"
define Props { kind: Option<Alert>, }
<text e-if="kind == Alert::Warning">warning</text>"#;
        let root = r#"import Item from "./item.ecml"
import type { Alert } from "egui_component"
<layout>
  <Item />
  <Item :kind="Alert::Warning" />
</layout>"#;
        let ctx = light_ctx();
        let mut view = load(root, &[("item.ecml", item)]).unwrap_or_else(|e| panic!("{e}"));
        let out = output(&ctx, &mut view, &mut App::default(), vec![]);
        assert_eq!(texts(&out), ["warning"]);
    }

    #[test]
    fn type_mistakes_are_load_errors() {
        let types = ("types.ecml", "define type P { n: u64, }");
        let item = |props: &str| {
            format!(
                "import type {{ P }} from \"./types.ecml\"\ndefine Props {{ {props} }}\n<text>x</text>"
            )
        };
        let root = "import Item from \"./item.ecml\"\n<Item n=\"1\" />";
        /// A root, the files it imports, and what its error says.
        type Case<'a> = (&'a str, Vec<(&'a str, String)>, &'a str);
        let cases: &[Case] = &[
            (
                "define enum E { A, B }\n<text>x</text>",
                vec![],
                "do not define enums",
            ),
            (
                "define type T { n: u64, }\n<text>x</text>",
                vec![],
                "belongs in a type file",
            ),
            (
                "import type { P } from \"./types.ecml\"\n<text>x</text>",
                vec![("types.ecml", "import Item from \"./item.ecml\"\ndefine type P { n: u64, }".into())],
                "type file imports components",
            ),
            (
                "import type { P } from \"./item.ecml\"\n<text>x</text>",
                vec![("item.ecml", "<text>x</text>".into())],
                "is a component file",
            ),
            (
                "import Types from \"./types.ecml\"\n<text>x</text>",
                vec![(types.0, types.1.into())],
                "is a type file",
            ),
            (
                "import type { Q } from \"./types.ecml\"\n<text>x</text>",
                vec![(types.0, types.1.into())],
                "defines no type 'Q'; it defines P",
            ),
            (
                root,
                vec![(types.0, types.1.into()), ("item.ecml", item("..P, n: bool,"))],
                "prop 'n' is defined twice",
            ),
            (
                root,
                vec![(types.0, types.1.into()), ("item.ecml", item("..Missing"))],
                "unknown type 'Missing'",
            ),
            (
                root,
                vec![
                    (types.0, types.1.into()),
                    ("item.ecml", "import type { Tone } from \"egcpkg_badge\"\ndefine Props { ..Tone }\n<text>x</text>".into()),
                ],
                "'Tone' is an enum",
            ),
            (
                "import type { A } from \"./types.ecml\"\n<text>x</text>",
                vec![("types.ecml", "define type A { ..B }\ndefine type B { ..A }".into())],
                "spreads itself: A -> B -> A",
            ),
            (
                "import type { Mood } from \"egcpkg_badge\"\n<text>x</text>",
                vec![],
                "exports no enum 'Mood'; it exports Size, Tone",
            ),
            (
                "import type { Tone } from \"egcpkg_other\"\n<text>x</text>",
                vec![],
                "package 'egcpkg_other' is not registered",
            ),
            (
                "import type { P } from \"./types.ecml\"\n<text>x</text>",
                vec![("types.ecml", "define type P { tone: Tone, }".into())],
                "unknown type 'Tone'",
            ),
            (
                "<text e-if=\"level == Tone::Danger\">x</text>",
                vec![],
                "unknown enum 'Tone'",
            ),
        ];
        for (root, files, expected) in cases {
            let files: Vec<(&str, &str)> = files.iter().map(|(n, t)| (*n, t.as_str())).collect();
            let message = error(root, &files);
            assert!(message.contains(expected), "{root}: {message}");
        }
        // A mistake in a type file points into it, even in a type nothing spreads.
        let message = error(
            "import type { P } from \"./types.ecml\"\n<text>x</text>",
            &[(
                "types.ecml",
                "define type P { n: u64, }\ndefine type Q {\n  n: u64 = -1,\n}",
            )],
        );
        assert!(message.starts_with("types.ecml:3:"), "{message}");
        // A type file is not a root.
        let message = match builder().load(Source::inline("types.ecml", TYPES)) {
            Ok(_) => panic!("a type file loads as a root"),
            Err(e) => e.message,
        };
        assert!(message.contains("type file"), "{message}");
        // Two enums of one name in one file need `as`.
        let message = View::<App>::builder()
            .enum_type::<Size>()
            .package(Package::inline("egcpkg_other").enum_type::<OtherSize>())
            .load(Source::inline(
                "app.ecml",
                "import type { Size } from \"egcpkg_other\"\n<text>x</text>",
            ))
            .err()
            .map(|e| e.message)
            .unwrap_or_default();
        assert!(message.contains("under another name"), "{message}");
    }

    mod other {
        #[derive(Clone, Copy, Debug, PartialEq, crate::ecml::Enum)]
        pub enum Size {
            Tiny,
        }
    }
    use other::Size as OtherSize;
}

/// `files` components in a chain, each nesting `levels` layouts around the next.
fn deep(files: usize, levels: usize) -> Source {
    let nested = |inner: &str| {
        let (open, close) = ("<layout>".repeat(levels), "</layout>".repeat(levels));
        format!("{open}{inner}{close}")
    };
    let mut source = Source::inline(
        "root.ecml",
        format!("import C1 from \"./c1.ecml\"\n{}", nested("<C1 />")),
    );
    for i in 1..files {
        let next = i + 1;
        let text = if next < files {
            format!(
                "import C{next} from \"./c{next}.ecml\"\n{}",
                nested(&format!("<C{next} />"))
            )
        } else {
            nested("<text>Deep</text>")
        };
        source = source.with_import(format!("c{i}.ecml"), text);
    }
    source
}
/// Windows gives the main thread 1 MB, and debug builds use far more stack than release
/// ones; the threads tests run on have 2 MB.
fn on_a_small_stack(f: impl FnOnce() + Send + 'static) {
    let thread = std::thread::Builder::new().stack_size(1024 * 1024);
    thread.spawn(f).unwrap().join().unwrap();
}

#[test]
fn templates_nested_to_the_limit_load_and_draw_on_a_small_stack() {
    on_a_small_stack(|| {
        // One file at the parser's own limit: 63 layouts and the text.
        let one = format!(
            "{}<text>Deep</text>{}",
            "<layout>".repeat(63),
            "</layout>".repeat(63)
        );
        // The instance and the text are elements too: 63 + 1 + 63 + 1 is 128.
        for source in [Source::inline("one.ecml", one), deep(2, 63)] {
            let mut view = View::<()>::builder().load(source).unwrap();
            let ctx = egui::Context::default();
            let output = ctx.run_ui(RawInput::default(), |ui| view.show(ui, &mut ()));
            assert!(view.last_error().is_none());
            let drawn = format!("{:?}", output.shapes).contains("Deep");
            output.drop_without_applying_deltas();
            assert!(drawn);
        }
    });
}

#[test]
fn nesting_past_the_limit_is_an_error_not_a_crash() {
    on_a_small_stack(|| {
        let error = View::<()>::builder().load(deep(30, 60)).err().unwrap();
        let message = error.to_string();
        assert!(
            message.contains("elements nest more than 128 deep"),
            "{message}"
        );
        assert!(message.starts_with("c2.ecml:"), "{message}");
    });
}
