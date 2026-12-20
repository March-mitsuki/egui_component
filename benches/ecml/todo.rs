use std::time::Duration;

use egui::{Align, Context, FullOutput, Id, Layout, Ui, UiBuilder, vec2};
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        checkbox::Checkbox,
        scroll_area::ScrollArea,
        text::Text,
        virtual_list::VirtualList,
    },
    ecml::{Source, View},
    theme::ButtonVariant,
};

const TEMPLATE: &str = r#"
<layout item_spacing.y="2.0">
    <layout e-for="todo in todos" id="row" main_dir="left_to_right" cross_align="center">
        <checkbox e-model="todo.done" aria_label="Completed" />
        <text>{{ todo.title }}</text>
        <button variant="ghost" @click="todo.remove">Delete</button>
    </layout>
</layout>
"#;

struct Todo {
    id: usize,
    title: String,
    done: bool,
}

struct State {
    todos: Vec<Todo>,
    active_only: bool,
}

impl State {
    fn remove(&mut self, id: usize) {
        self.todos.retain(|todo| todo.id != id);
    }

    fn visible(&self) -> impl Iterator<Item = &Todo> {
        self.todos
            .iter()
            .filter(|todo| !self.active_only || !todo.done)
    }
}

fn view() -> View<State> {
    View::<State>::builder()
        .list(
            "todos",
            |state| Box::new(state.visible()),
            |state, id| state.todos.iter_mut().find(|todo| todo.id == *id),
            |todo| todo.id,
            |row| {
                row.model("done", |todo| todo.done, |todo, value| todo.done = value)
                    .bind("title", |_, todo| todo.title.clone())
                    .on("remove", |state, id| state.remove(*id))
            },
        )
        .load(Source::inline("todo.ecml", TEMPLATE))
        .unwrap()
}

// The scoped control mirrors ECML's root, loop, row, and leaf Ui topology.
fn node_scope<const SCOPED: bool>(ui: &mut Ui, id: Id, draw: impl FnOnce(&mut Ui)) {
    if SCOPED {
        ui.scope_builder(UiBuilder::new().scope_id(id), draw);
    } else {
        draw(ui);
    }
}

fn draw_rows<const SCOPED: bool>(ui: &mut Ui, state: &mut State) {
    let mut remove = None;
    let list_id = Id::unique("todo");
    for todo in state
        .todos
        .iter_mut()
        .filter(|todo| !state.active_only || !todo.done)
    {
        let row_id = list_id.with(todo.id);
        ui.scope_builder(UiBuilder::new().scope_id(row_id), |ui| {
            draw_row::<SCOPED>(ui, todo, row_id, &mut remove);
        });
    }
    if let Some(id) = remove {
        state.remove(id);
    }
}

fn draw_row<const SCOPED: bool>(
    ui: &mut Ui,
    todo: &mut Todo,
    row_id: Id,
    remove: &mut Option<usize>,
) {
    ui.horizontal(|ui| {
        node_scope::<SCOPED>(ui, row_id.with("checkbox"), |ui| {
            ui.add(Checkbox::without_text(&mut todo.done).aria_label("Completed"));
        });
        node_scope::<SCOPED>(ui, row_id.with("title"), |ui| {
            ui.add(Text::new(&todo.title));
        });
        node_scope::<SCOPED>(ui, row_id.with("delete"), |ui| {
            let ghost = ButtonStyle::builder()
                .variant(ButtonVariant::Ghost)
                .build(ui);
            if ui.add(Button::new("Delete").style(ghost)).clicked() {
                *remove = Some(todo.id);
            }
        });
    });
}

fn draw_rust<const SCOPED: bool>(ui: &mut Ui, state: &mut State) {
    node_scope::<SCOPED>(ui, Id::unique("todo root"), |ui| {
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            node_scope::<SCOPED>(ui, Id::unique("todo loop"), |ui| {
                draw_rows::<SCOPED>(ui, state)
            });
        });
    });
}

#[derive(Clone, Copy)]
enum Mode {
    Rust,
    Scoped,
    Ecml,
}

impl Mode {
    #[cfg(feature = "ecml-bench")]
    const ALL: [Self; 3] = [Self::Rust, Self::Scoped, Self::Ecml];
    const LABELS: [&str; 3] = ["Rust", "Rust + scope", "ECML"];

    fn parse(value: &str) -> Self {
        match value {
            "rust" => Self::Rust,
            "scoped" => Self::Scoped,
            "ecml" => Self::Ecml,
            _ => panic!("expected rust, scoped, or ecml"),
        }
    }
}

struct List {
    context: Context,
    state: State,
    view: Option<View<State>>,
    rows: usize,
    mode: Mode,
}

impl List {
    fn new(rows: usize, mode: Mode) -> Self {
        Self {
            context: crate::context(),
            state: State {
                todos: (0..rows)
                    .map(|id| Todo {
                        id,
                        title: format!("Todo {id:04}"),
                        done: id % 2 == 0,
                    })
                    .collect(),
                active_only: false,
            },
            view: matches!(mode, Mode::Ecml).then(view),
            rows,
            mode,
        }
    }

    fn frame(&mut self) -> (Duration, FullOutput) {
        // Give every row room to paint. A scrolling or virtualized list is a
        // different workload and could hide the cost of building all rows.
        self.frame_with(|draw, ui| draw(ui))
    }

    fn frame_with(
        &mut self,
        mut measure: impl FnMut(&mut dyn FnMut(&mut Ui), &mut Ui),
    ) -> (Duration, FullOutput) {
        crate::frame(
            &self.context,
            vec2(640.0, self.rows as f32 * 48.0),
            Vec::new(),
            |ui| {
                measure(
                    &mut |ui| match self.mode {
                        Mode::Rust => draw_rust::<false>(ui, &mut self.state),
                        Mode::Scoped => draw_rust::<true>(ui, &mut self.state),
                        Mode::Ecml => self.view.as_mut().unwrap().show(ui, &mut self.state),
                    },
                    ui,
                )
            },
        )
    }

    fn check_rows(&mut self) {
        let (_, output) = self.frame();
        let expected: Vec<_> = self
            .state
            .visible()
            .flat_map(|todo| [todo.title.as_str(), "Delete"])
            .collect();
        assert_eq!(
            crate::painted_text(&output),
            expected,
            "painted Todo rows and order"
        );
        if let Some(view) = &self.view {
            assert!(view.last_error().is_none());
        }
        output.drop_without_applying_deltas();
    }

    fn redraw(&mut self) -> Duration {
        let (time, output) = self.frame();
        output.drop_without_applying_deltas();
        time
    }

    fn filter(&mut self) -> Duration {
        self.state.active_only = false;
        self.redraw();
        self.state.active_only = true;
        self.redraw()
    }

    fn reorder(&mut self) -> Duration {
        self.state.todos.reverse();
        self.redraw()
    }
}

pub fn run() {
    println!("\nECML Todo");
    for (rows, frames_per_sample) in [(20, 300), (100, 100), (1_000, 25)] {
        let mut rust = List::new(rows, Mode::Rust);
        let mut ecml = List::new(rows, Mode::Ecml);
        rust.check_rows();
        ecml.check_rows();
        if rows == 20 {
            crate::compare(
                "20 of 20 rows, idle",
                frames_per_sample,
                || rust.redraw(),
                || ecml.redraw(),
            );
        } else {
            let mut scoped = List::new(rows, Mode::Scoped);
            scoped.check_rows();
            let [rust, scoped, ecml] = crate::compare_modes(
                &format!("{rows} of {rows} rows, idle"),
                frames_per_sample,
                Mode::LABELS,
                [&mut || rust.redraw(), &mut || scoped.redraw(), &mut || {
                    ecml.redraw()
                }],
            );
            println!("    Scope control   {:+.2} us/frame", scoped - rust);
            println!("    ECML - scoped   {:+.2} us/frame", ecml - scoped);
        }
    }

    let mut rust = List::new(100, Mode::Rust);
    let mut ecml = List::new(100, Mode::Ecml);
    for list in [&mut rust, &mut ecml] {
        list.state.active_only = true;
        list.check_rows();
    }
    crate::compare(
        "50 of 100 rows, first frame after filtering",
        100,
        || rust.filter(),
        || ecml.filter(),
    );

    for list in [&mut rust, &mut ecml] {
        list.state.active_only = false;
        list.state.todos.reverse();
        list.check_rows();
    }
    crate::compare(
        "100 of 100 rows, first frame after reversing row order",
        100,
        || rust.reorder(),
        || ecml.reorder(),
    );
}

pub fn profile(args: &[String]) {
    let [mode, rows, seconds] = args else {
        panic!("usage: --profile-todo <rust|scoped|ecml> <rows> <seconds>");
    };
    let mut list = List::new(rows.parse().unwrap(), Mode::parse(mode));
    list.check_rows();
    for _ in 0..100 {
        list.redraw();
    }
    println!("Profiling {mode}, {rows} rows, PID {}", std::process::id());
    let start = std::time::Instant::now();
    let duration = Duration::from_secs(seconds.parse().unwrap());
    while start.elapsed() < duration {
        std::hint::black_box(list.redraw());
    }
}

#[cfg(feature = "ecml-bench")]
pub fn allocations() {
    for rows in [100, 1_000] {
        println!("Todo, {rows} rows");
        for (mode, label) in Mode::ALL.into_iter().zip(Mode::LABELS) {
            let mut list = List::new(rows, mode);
            list.check_rows();
            for _ in 0..100 {
                list.redraw();
            }
            let mut totals = crate::allocation::Counts::default();
            const FRAMES: usize = 100;
            for _ in 0..FRAMES {
                let (_, output) = list.frame_with(|draw, ui| {
                    totals += crate::allocation::count(|| draw(ui));
                });
                output.drop_without_applying_deltas();
            }
            println!(
                "    {label:<12} {:>8.1} allocation calls/frame   {:>10.1} requested bytes/frame",
                totals.calls as f64 / FRAMES as f64,
                totals.bytes as f64 / FRAMES as f64,
            );
        }
    }
}

const SCROLLED: &str = r#"
<scroll_area>
    <layout item_spacing.y="2.0">
        <layout e-for="todo in todos" id="row" main_dir="left_to_right" cross_align="center">
            <checkbox e-model="todo.done" aria_label="Completed" />
            <text>{{ todo.title }}</text>
            <button variant="ghost" @click="todo.remove">Delete</button>
        </layout>
    </layout>
</scroll_area>
"#;
const VIRTUAL: &str = r#"
<scroll_area>
    <layout item_spacing.y="2.0">
        <virtual_list>
            <layout e-for="todo in todos" id="row" main_dir="left_to_right" cross_align="center">
                <checkbox e-model="todo.done" aria_label="Completed" />
                <text>{{ todo.title }}</text>
                <button variant="ghost" @click="todo.remove">Delete</button>
            </layout>
        </virtual_list>
    </layout>
</scroll_area>
"#;

/// A long list in a scroll area of one window's height, drawn whole or virtualized.
struct Scrolled {
    context: Context,
    state: State,
    view: Option<View<State>>,
    virtualized: bool,
}

impl Scrolled {
    const LABELS: [&str; 4] = ["Rust", "Rust virtual", "ECML", "ECML virtual"];

    fn new(rows: usize, ecml: bool, virtualized: bool) -> Self {
        let template = if virtualized { VIRTUAL } else { SCROLLED };
        Self {
            context: crate::context(),
            state: List::new(rows, Mode::Rust).state,
            view: ecml.then(|| {
                View::<State>::builder()
                    .list(
                        "todos",
                        |state| Box::new(state.visible()),
                        |state, id| state.todos.iter_mut().find(|todo| todo.id == *id),
                        |todo| todo.id,
                        |row| {
                            row.model("done", |todo| todo.done, |todo, value| todo.done = value)
                                .bind("title", |_, todo| todo.title.clone())
                                .on("remove", |state, id| state.remove(*id))
                        },
                    )
                    .load(Source::inline("scrolled.ecml", template))
                    .unwrap()
            }),
            virtualized,
        }
    }

    fn redraw(&mut self) -> Duration {
        let (time, output) = crate::frame(&self.context, vec2(640.0, 600.0), Vec::new(), |ui| {
            if let Some(view) = &mut self.view {
                view.show(ui, &mut self.state);
                return;
            }
            let (state, virtualized) = (&mut self.state, self.virtualized);
            ScrollArea::vertical().id_salt("todo").show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                if !virtualized {
                    draw_rows::<false>(ui, state);
                    return;
                }
                let mut remove = None;
                VirtualList::new("rows").show(
                    ui,
                    state.todos.iter_mut(),
                    |todo| todo.id,
                    |ui, todo| {
                        let row_id = ui.scope_id();
                        draw_row::<false>(ui, todo, row_id, &mut remove);
                    },
                );
                if let Some(id) = remove {
                    state.remove(id);
                }
            });
        });
        output.drop_without_applying_deltas();
        time
    }
}

pub fn run_scrolled() {
    println!("\nECML Todo in a scroll area");
    for (rows, frames_per_sample) in [(1_000, 10), (10_000, 3)] {
        let mut modes = [
            Scrolled::new(rows, false, false),
            Scrolled::new(rows, false, true),
            Scrolled::new(rows, true, false),
            Scrolled::new(rows, true, true),
        ];
        let [a, b, c, d] = &mut modes;
        crate::compare_modes(
            &format!("{rows} rows, about 20 in view, idle"),
            frames_per_sample,
            Scrolled::LABELS,
            [
                &mut || a.redraw(),
                &mut || b.redraw(),
                &mut || c.redraw(),
                &mut || d.redraw(),
            ],
        );
    }
}
