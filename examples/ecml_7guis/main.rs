//! 7GUIs (https://eugenkiss.github.io/7guis/), tasks 1 to 6, in ECML: the acceptance
//! example for forms, validators, dialogs and Rust widgets. Cells (task 7) is left out.
use egui_component::{
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    ecml,
    font::manager::FontManager,
    theme::UiTheme,
};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
enum Task {
    #[default]
    Counter,
    Temperature,
    Flight,
    Timer,
    Crud,
    Circles,
}
impl Task {
    const ALL: [Self; 6] = [
        Self::Counter,
        Self::Temperature,
        Self::Flight,
        Self::Timer,
        Self::Crud,
        Self::Circles,
    ];
    fn name(self) -> &'static str {
        match self {
            Self::Counter => "counter",
            Self::Temperature => "temperature",
            Self::Flight => "flight",
            Self::Timer => "timer",
            Self::Crud => "crud",
            Self::Circles => "circles",
        }
    }
    fn summary(self) -> &'static str {
        match self {
            Self::Counter => "1 · Counter: state and events",
            Self::Temperature => "2 · Temperature Converter: bidirectional data flow",
            Self::Flight => "3 · Flight Booker: constraints and validation",
            Self::Timer => "4 · Timer: concurrency and time",
            Self::Crud => "5 · CRUD: lists, selection and filtering",
            Self::Circles => "6 · Circle Drawer: custom drawing, undo and redo",
        }
    }
}

// --- 2. Temperature Converter ---------------------------------------------------------

fn parse_number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|n| n.is_finite())
}
/// One decimal at most: `32`, `98.6`.
fn format_number(n: f64) -> String {
    let rounded = (n * 10.0).round() / 10.0;
    // Avoid "-0".
    format!("{}", rounded + 0.0)
}
fn invalid_number(text: &str) -> bool {
    !text.trim().is_empty() && parse_number(text).is_none()
}

// --- 3. Flight Booker -----------------------------------------------------------------

/// A date as `(year, month, day)`, so tuples compare chronologically.
type Date = (i32, u32, u32);

/// Parses `dd.mm.yyyy`, the format 7GUIs uses.
fn parse_date(text: &str) -> Option<Date> {
    let mut parts = text.trim().split('.');
    let (d, m, y) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() || d.len() != 2 || m.len() != 2 || y.len() != 4 {
        return None;
    }
    let (day, month, year) = (d.parse::<u32>().ok()?, m.parse().ok()?, y.parse().ok()?);
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return None,
    };
    (1..=days).contains(&day).then_some((year, month, day))
}

struct Flight {
    one_way: bool,
    start: String,
    back: String,
    /// The confirmation shown in the dialog; `Some` while it is open.
    booked: Option<String>,
}
impl Default for Flight {
    fn default() -> Self {
        Self {
            one_way: true,
            start: "03.12.2026".into(),
            back: "03.12.2026".into(),
            booked: None,
        }
    }
}
impl Flight {
    fn start_error(&self) -> Result<Date, String> {
        parse_date(&self.start).ok_or_else(|| "Use the format dd.mm.yyyy".to_owned())
    }
    fn return_error(&self) -> Result<(), String> {
        if self.one_way {
            return Ok(());
        }
        let back = parse_date(&self.back).ok_or_else(|| "Use the format dd.mm.yyyy".to_owned())?;
        match self.start_error() {
            Ok(start) if back < start => Err("The return flight is before departure".into()),
            _ => Ok(()),
        }
    }
    fn can_book(&self) -> bool {
        self.start_error().is_ok() && self.return_error().is_ok()
    }
}

// --- 4. Timer -------------------------------------------------------------------------

struct Timer {
    elapsed: f32,
    duration: f32,
    /// egui's input time on the last tick, to measure the time between frames.
    last_tick: Option<f64>,
}
impl Default for Timer {
    fn default() -> Self {
        Self {
            elapsed: 0.0,
            duration: 10.0,
            last_tick: None,
        }
    }
}
impl Timer {
    /// Advances the elapsed time to `now`, stopping at the duration. Returns whether it
    /// is still running, so the host keeps repainting.
    fn tick(&mut self, now: f64) -> bool {
        let dt = self
            .last_tick
            .map_or(0.0, |last| (now - last).max(0.0) as f32);
        self.last_tick = Some(now);
        self.elapsed = (self.elapsed + dt).min(self.duration);
        self.elapsed < self.duration
    }
}

// --- 5. CRUD --------------------------------------------------------------------------

struct Person {
    id: u64,
    name: String,
    surname: String,
}
#[derive(Default)]
struct Crud {
    people: Vec<Person>,
    next_id: u64,
    prefix: String,
    selected: Option<u64>,
    name: String,
    surname: String,
}
impl Crud {
    fn add(&mut self, name: &str, surname: &str) {
        self.next_id += 1;
        self.people.push(Person {
            id: self.next_id,
            name: name.into(),
            surname: surname.into(),
        });
    }
    fn shows(&self, person: &Person) -> bool {
        person
            .surname
            .to_lowercase()
            .starts_with(&self.prefix.trim().to_lowercase())
    }
    /// The selection, while it passes the filter; a hidden person cannot be changed.
    fn selected(&self) -> Option<u64> {
        self.selected
            .filter(|id| self.people.iter().any(|p| p.id == *id && self.shows(p)))
    }
    fn entered(&self) -> bool {
        !self.name.trim().is_empty() && !self.surname.trim().is_empty()
    }
}

// --- 6. Circle Drawer -----------------------------------------------------------------

#[derive(Clone, PartialEq, Debug)]
struct Circle {
    /// Relative to the canvas's top-left corner.
    center: egui::Pos2,
    diameter: f32,
}
struct Adjusting {
    index: usize,
    /// The circles when the dialog opened, recorded as one undo step on close.
    before: Vec<Circle>,
}
#[derive(Default)]
struct Circles {
    circles: Vec<Circle>,
    undo: Vec<Vec<Circle>>,
    redo: Vec<Vec<Circle>>,
    /// The circle whose context menu is open.
    menu: Option<usize>,
    adjusting: Option<Adjusting>,
}
impl Circles {
    const DIAMETER: f32 = 40.0;
    /// The circle under `pos` whose center is nearest, as 7GUIs selects.
    fn at(&self, pos: egui::Pos2) -> Option<usize> {
        self.circles
            .iter()
            .enumerate()
            .map(|(i, c)| (i, c.center.distance(pos), c.diameter / 2.0))
            .filter(|(_, distance, radius)| distance <= radius)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, ..)| i)
    }
    fn record(&mut self, before: Vec<Circle>) {
        self.undo.push(before);
        self.redo.clear();
    }
    fn add(&mut self, center: egui::Pos2) {
        self.record(self.circles.clone());
        self.circles.push(Circle {
            center,
            diameter: Self::DIAMETER,
        });
    }
    fn open_adjust(&mut self, index: usize) {
        if index < self.circles.len() {
            self.menu = None;
            self.adjusting = Some(Adjusting {
                index,
                before: self.circles.clone(),
            });
        }
    }
    fn close_adjust(&mut self) {
        if let Some(adjusting) = self.adjusting.take()
            && adjusting.before != self.circles
        {
            self.record(adjusting.before);
        }
    }
    fn undo(&mut self) {
        if let Some(before) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.circles, before));
        }
    }
    fn redo(&mut self) {
        if let Some(after) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.circles, after));
        }
    }
}

#[derive(Default)]
struct State {
    /// The host sets egui's dark or light mode from it.
    dark: bool,
    task: Task,
    count: i64,
    celsius: String,
    fahrenheit: String,
    flight: Flight,
    timer: Timer,
    crud: Crud,
    circles: Circles,
}

fn builder() -> ecml::Builder<State> {
    ecml::View::<State>::builder()
        .model("dark", |s| s.dark, |s, value| s.dark = value)
        .model(
            "task",
            |s| s.task.name().to_owned(),
            |s, value| {
                if let Some(task) = Task::ALL.into_iter().find(|t| t.name() == value) {
                    s.task = task;
                }
            },
        )
        .bind("task_summary", |s| s.task.summary().to_owned())
        .bind("task_is_counter", |s| s.task == Task::Counter)
        .bind("task_is_temperature", |s| s.task == Task::Temperature)
        .bind("task_is_flight", |s| s.task == Task::Flight)
        .bind("task_is_timer", |s| s.task == Task::Timer)
        .bind("task_is_crud", |s| s.task == Task::Crud)
        // 1. Counter. A read-only field still needs a model; its setter ignores writes.
        .model("count_text", |s| s.count.to_string(), |_, _| {})
        .on("increment", |s| s.count += 1)
        // 2. Temperature Converter: each setter keeps what was typed and, when it is a
        // number, rewrites the other field.
        .model(
            "celsius",
            |s| s.celsius.clone(),
            |s, value| {
                if let Some(c) = parse_number(&value) {
                    s.fahrenheit = format_number(c * 9.0 / 5.0 + 32.0);
                }
                s.celsius = value;
            },
        )
        .model(
            "fahrenheit",
            |s| s.fahrenheit.clone(),
            |s, value| {
                if let Some(f) = parse_number(&value) {
                    s.celsius = format_number((f - 32.0) * 5.0 / 9.0);
                }
                s.fahrenheit = value;
            },
        )
        .bind("celsius_invalid", |s| invalid_number(&s.celsius))
        .bind("fahrenheit_invalid", |s| invalid_number(&s.fahrenheit))
        // 3. Flight Booker. The select writes a String; Rust maps it to its bool.
        .model(
            "flight_kind",
            |s| {
                if s.flight.one_way {
                    "one_way"
                } else {
                    "return"
                }
                .to_owned()
            },
            |s, value| s.flight.one_way = value == "one_way",
        )
        .bind("one_way", |s| s.flight.one_way)
        .model(
            "start_date",
            |s| s.flight.start.clone(),
            |s, v| s.flight.start = v,
        )
        .model(
            "return_date",
            |s| s.flight.back.clone(),
            |s, v| s.flight.back = v,
        )
        .validator("start_date_valid", |s| s.flight.start_error().map(drop))
        .validator("return_date_valid", |s| s.flight.return_error())
        .bind("start_malformed", |s| parse_date(&s.flight.start).is_none())
        .bind("return_malformed", |s| {
            !s.flight.one_way && parse_date(&s.flight.back).is_none()
        })
        .bind("can_book", |s| s.flight.can_book())
        .on("book", |s| {
            let f = &mut s.flight;
            f.booked = Some(if f.one_way {
                format!("You have booked a one-way flight on {}.", f.start.trim())
            } else {
                format!(
                    "You have booked a return flight from {} to {}.",
                    f.start.trim(),
                    f.back.trim()
                )
            });
        })
        .on("reset_flight", |s| s.flight = Flight::default())
        .model(
            "booked_open",
            |s| s.flight.booked.is_some(),
            |s, open| {
                if !open {
                    s.flight.booked = None;
                }
            },
        )
        .bind("booked_message", |s| {
            s.flight.booked.clone().unwrap_or_default()
        })
        // 4. Timer. The host advances `elapsed`; the slider changes the duration, and the
        // elapsed time never passes it.
        .bind("timer_ratio", |s| {
            let t = &s.timer;
            if t.duration <= 0.0 {
                1.0
            } else {
                (t.elapsed / t.duration).clamp(0.0, 1.0)
            }
        })
        .bind("elapsed_text", |s| format!("{:.1} s", s.timer.elapsed))
        .bind("duration_text", |s| format!("{:.1} s", s.timer.duration))
        .model(
            "duration",
            |s| s.timer.duration,
            |s, value| {
                s.timer.duration = value;
                s.timer.elapsed = s.timer.elapsed.min(value);
            },
        )
        .on("reset_timer", |s| s.timer.elapsed = 0.0)
        // 5. CRUD
        .model(
            "prefix",
            |s| s.crud.prefix.clone(),
            |s, v| s.crud.prefix = v,
        )
        .model("name", |s| s.crud.name.clone(), |s, v| s.crud.name = v)
        .model(
            "surname",
            |s| s.crud.surname.clone(),
            |s, v| s.crud.surname = v,
        )
        .bind("no_people", |s| {
            !s.crud.people.iter().any(|p| s.crud.shows(p))
        })
        .bind("can_create", |s| s.crud.entered())
        .bind("can_update", |s| {
            s.crud.selected().is_some() && s.crud.entered()
        })
        .bind("has_selection", |s| s.crud.selected().is_some())
        .on("create", |s| {
            let c = &mut s.crud;
            let (name, surname) = (c.name.trim().to_owned(), c.surname.trim().to_owned());
            c.add(&name, &surname);
            c.selected = Some(c.next_id);
        })
        .on("update", |s| {
            let c = &mut s.crud;
            if let Some(id) = c.selected()
                && let Some(p) = c.people.iter_mut().find(|p| p.id == id)
            {
                p.name = c.name.trim().to_owned();
                p.surname = c.surname.trim().to_owned();
            }
        })
        .on("delete", |s| {
            let c = &mut s.crud;
            if let Some(id) = c.selected() {
                c.people.retain(|p| p.id != id);
                c.selected = None;
            }
        })
        .list(
            "people",
            |s| Box::new(s.crud.people.iter().filter(move |p| s.crud.shows(p))),
            |s, id| s.crud.people.iter_mut().find(|p| p.id == *id),
            |p| p.id,
            |row| {
                row.bind("label", |_, p| format!("{}, {}", p.surname, p.name))
                    .bind("selected", |s, p| s.crud.selected == Some(p.id))
                    .on("select", |s, id| {
                        let c = &mut s.crud;
                        if let Some(p) = c.people.iter().find(|p| p.id == *id) {
                            c.name = p.name.clone();
                            c.surname = p.surname.clone();
                            c.selected = Some(*id);
                        }
                    })
            },
        )
        // 6. Circle Drawer
        .bind("can_undo", |s| !s.circles.undo.is_empty())
        .bind("can_redo", |s| !s.circles.redo.is_empty())
        .on("undo", |s| s.circles.undo())
        .on("redo", |s| s.circles.redo())
        .model(
            "adjusting",
            |s| s.circles.adjusting.is_some(),
            |s, open| {
                if !open {
                    s.circles.close_adjust();
                }
            },
        )
        .bind("adjust_title", |s| {
            let c = &s.circles;
            match c.adjusting.as_ref().and_then(|a| c.circles.get(a.index)) {
                Some(circle) => format!(
                    "Adjust diameter of circle at ({:.0}, {:.0})",
                    circle.center.x, circle.center.y
                ),
                None => "Adjust diameter".to_owned(),
            }
        })
        // Changes the circle live; the dialog's close records the whole change as one
        // undo step.
        .model(
            "diameter",
            |s| {
                let c = &s.circles;
                c.adjusting
                    .as_ref()
                    .and_then(|a| c.circles.get(a.index))
                    .map_or(Circles::DIAMETER, |circle| circle.diameter)
            },
            |s, value| {
                let c = &mut s.circles;
                if let Some(a) = &c.adjusting
                    && let Some(circle) = c.circles.get_mut(a.index)
                {
                    circle.diameter = value;
                }
            },
        )
        .widget("canvas", |w| w.show(canvas))
}

/// The Circle Drawer's canvas: egui painting and input, which ECML has no tags for.
/// It reads the state and changes it through `cx.update`, like any Rust widget.
fn canvas(ui: &mut egui::Ui, cx: &mut ecml::Cx<State>) -> egui::Response {
    let size = egui::vec2(ui.available_width(), 360.0);
    let (response, painter) = ui.allocate_painter(size, egui::Sense::click());
    let rect = response.rect;
    let colors = &egui_component::theme::current(ui).colors;
    let (fill, stroke, highlight) = (colors.bg.base, colors.fg.base, colors.gray.l3);
    let border = colors.gray.l1;
    let c = &cx.state().circles;
    let hovered = response
        .hover_pos()
        .and_then(|p| c.at(p - rect.min.to_vec2()));
    // While a menu or the dialog is open, its circle stays selected.
    let open = c.adjusting.as_ref().map(|a| a.index).or(c.menu);
    let selected = open.or(hovered);
    painter.rect(
        rect,
        8.0,
        fill,
        egui::Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let clip = painter.with_clip_rect(rect.shrink(1.0));
    for (i, circle) in c.circles.iter().enumerate() {
        let fill = if selected == Some(i) {
            highlight
        } else {
            egui::Color32::TRANSPARENT
        };
        clip.circle(
            rect.min + circle.center.to_vec2(),
            circle.diameter / 2.0,
            fill,
            egui::Stroke::new(1.5, stroke),
        );
    }
    let menu = c.menu;
    if response.clicked()
        && hovered.is_none()
        && let Some(pos) = response.interact_pointer_pos()
    {
        let center = pos - rect.min.to_vec2();
        cx.update(move |s| s.circles.add(center));
    }
    if response.secondary_clicked() && hovered != menu {
        cx.update(move |s| s.circles.menu = hovered);
    }
    // egui opens the menu on the secondary click of the frame it is asked for, so it
    // is asked for over a circle, and afterwards while it is open.
    if hovered.is_some() || menu.is_some() {
        let target = menu.or(hovered);
        let shown = response.context_menu(|ui| {
            if ui.button("Adjust diameter…").clicked() {
                if let Some(index) = target {
                    cx.update(move |s| s.circles.open_adjust(index));
                }
                ui.close();
            }
        });
        if shown.is_none() && menu.is_some() {
            cx.update(|s| s.circles.menu = None);
        }
    }
    response
}

struct App {
    state: State,
    view: ecml::View<State>,
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        FONT_MANAGER.apply(ui.ctx());
        // The Timer runs whichever task is shown, as a background job would.
        let now = ui.input(|i| i.time);
        if self.state.timer.tick(now) {
            ui.ctx().request_repaint();
        }
        // The template's theme button flips `dark` in the state; the host sets egui's
        // visuals from it, and the components draw the theme's dark or light half to
        // match. The pass is drawn again so this frame already shows the new mode.
        if ui.visuals().dark_mode != self.state.dark {
            ui.ctx().set_theme(if self.state.dark {
                egui::Theme::Dark
            } else {
                egui::Theme::Light
            });
            ui.ctx().request_discard("switch between light and dark");
        }
        let page = egui_component::theme::current(ui).colors.bg.base;
        let panel = egui::Frame::central_panel(ui.style()).fill(page);
        egui::CentralPanel::default().frame(panel).show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.view.show(ui, &mut self.state);
            });
        });
    }
}
/// Noto Sans CJK; see the todo example. Face 2 draws Simplified Chinese shapes.
fn load_fonts() -> anyhow::Result<()> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/assets/NotoSansCJK-VF.otf.ttc"
    );
    let data = FontManager::read_file(path)?;
    FONT_MANAGER.load_from_bytes(DEFAULT_FONT_FAMILY_ALIAS, data, 2)?;
    Ok(())
}

fn initial_state() -> State {
    let mut state = State {
        dark: true,
        ..Default::default()
    };
    for (name, surname) in [("Hans", "Emil"), ("Max", "Mustermann"), ("Roman", "Tisch")] {
        state.crud.add(name, surname);
    }
    state
}

fn main() -> eframe::Result {
    if let Err(error) = load_fonts() {
        eprintln!("Using egui's default fonts: {error}");
    }
    let view = builder()
        .load(ecml::source!("examples/ecml_7guis/guis.ecml"))
        .expect("initial ECML template must be valid");
    let app = App {
        state: initial_state(),
        view,
    };
    eframe::run_native(
        "ECML 7GUIs — edit examples/ecml_7guis/*.ecml",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([720.0, 820.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
            egui_component::set_theme(&cc.egui_ctx, theme);
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput};

    fn frame(
        ctx: &egui::Context,
        view: &mut ecml::View<State>,
        state: &mut State,
        events: Vec<Event>,
    ) -> Vec<(String, egui::Rect)> {
        let mut texts = vec![];
        // A frame and its follow-up pass, as egui does after an interaction.
        for events in [events, vec![]] {
            let output = ctx.run_ui(
                RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(720.0, 820.0),
                    )),
                    ..Default::default()
                },
                |ui| view.show(ui, state),
            );
            texts = drawn_texts(&output);
            output.drop_without_applying_deltas();
        }
        texts
    }
    /// The texts drawn on a frame's last pass, with where they are.
    fn drawn_texts(output: &egui::FullOutput) -> Vec<(String, egui::Rect)> {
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
        let mut out = vec![];
        for clipped in &output.shapes {
            collect(&clipped.shape, &mut out);
        }
        out
    }
    fn shows(texts: &[(String, egui::Rect)], wanted: &str) -> bool {
        texts.iter().any(|(text, _)| text == wanted)
    }
    fn click(ctx: &egui::Context, view: &mut ecml::View<State>, state: &mut State, id: &str) {
        let rect = view
            .response(id)
            .unwrap_or_else(|| panic!("{id} is not drawn"))
            .rect;
        assert!(
            ctx.content_rect().contains_rect(rect),
            "{id} is outside the window"
        );
        click_at(ctx, view, state, rect.center(), PointerButton::Primary);
    }
    fn click_at(
        ctx: &egui::Context,
        view: &mut ecml::View<State>,
        state: &mut State,
        pos: Pos2,
        button: PointerButton,
    ) {
        for pressed in [true, false] {
            frame(
                ctx,
                view,
                state,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
    }
    /// Focuses a text field and replaces its text.
    fn type_into(
        ctx: &egui::Context,
        view: &mut ecml::View<State>,
        state: &mut State,
        id: &str,
        text: &str,
    ) {
        click(ctx, view, state, id);
        // The cursor is at the end after the click; erase what is there, then type.
        let mut events = vec![key(egui::Key::Backspace); 32];
        events.push(Event::Text(text.into()));
        frame(ctx, view, state, events);
    }
    fn key(key: egui::Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }
    }
    fn setup(task: Task) -> (egui::Context, ecml::View<State>, State) {
        let ctx = egui::Context::default();
        let mut view = builder().load(inline_source()).unwrap();
        let mut state = initial_state();
        state.task = task;
        frame(&ctx, &mut view, &mut state, vec![]);
        (ctx, view, state)
    }

    /// The templates, without the file watcher.
    fn inline_source() -> ecml::Source {
        ecml::Source::inline("guis.ecml", include_str!("guis.ecml"))
            .with_import("panel.ecml", include_str!("panel.ecml"))
            .with_import("counter.ecml", include_str!("counter.ecml"))
            .with_import("temperature.ecml", include_str!("temperature.ecml"))
            .with_import("flight_booker.ecml", include_str!("flight_booker.ecml"))
            .with_import("timer.ecml", include_str!("timer.ecml"))
            .with_import("crud.ecml", include_str!("crud.ecml"))
            .with_import("circle_drawer.ecml", include_str!("circle_drawer.ecml"))
    }

    #[test]
    fn the_task_switcher_shows_one_task_at_a_time() {
        let (ctx, mut view, mut state) = setup(Task::Counter);
        assert!(view.response("counter.increment").is_some());
        let tasks = view.response("task").unwrap().rect;
        // Six equal choices: the last one is Circles.
        let pos = tasks.right_center() - egui::vec2(tasks.width() / 12.0, 0.0);
        click_at(&ctx, &mut view, &mut state, pos, PointerButton::Primary);
        assert_eq!(state.task, Task::Circles);
        assert!(view.response("counter.increment").is_none());
        assert!(view.response("circles.canvas").is_some());
        assert!(view.last_error().is_none());
    }

    #[test]
    fn counter_counts() {
        let (ctx, mut view, mut state) = setup(Task::Counter);
        for _ in 0..3 {
            click(&ctx, &mut view, &mut state, "counter.increment");
        }
        assert_eq!(state.count, 3);
        // The field is read-only.
        type_into(&ctx, &mut view, &mut state, "counter.count", "99");
        assert_eq!(state.count, 3);
    }

    #[test]
    fn temperatures_convert_both_ways_and_ignore_text() {
        let (ctx, mut view, mut state) = setup(Task::Temperature);
        type_into(&ctx, &mut view, &mut state, "temperature.celsius", "100");
        assert_eq!(state.fahrenheit, "212");
        type_into(
            &ctx,
            &mut view,
            &mut state,
            "temperature.fahrenheit",
            "98.6",
        );
        assert_eq!(state.celsius, "37");
        type_into(&ctx, &mut view, &mut state, "temperature.celsius", "abc");
        assert_eq!(
            state.fahrenheit, "98.6",
            "text leaves the other field alone"
        );
        assert!(invalid_number(&state.celsius));
    }

    #[test]
    fn flights_validate_dates_and_book() {
        let (ctx, mut view, mut state) = setup(Task::Flight);
        assert_eq!(parse_date("29.02.2024"), Some((2024, 2, 29)));
        assert_eq!(parse_date("29.02.2026"), None);
        type_into(&ctx, &mut view, &mut state, "flight.start", "32.12.2026");
        // The error shows once the field loses focus.
        let texts = frame(&ctx, &mut view, &mut state, vec![key(egui::Key::Tab)]);
        assert!(shows(&texts, "Use the format dd.mm.yyyy"));
        assert!(!state.flight.can_book());
        type_into(&ctx, &mut view, &mut state, "flight.start", "24.12.2026");
        click(&ctx, &mut view, &mut state, "flight.book");
        frame(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(
            state.flight.booked.as_deref(),
            Some("You have booked a one-way flight on 24.12.2026.")
        );
        click(&ctx, &mut view, &mut state, "flight.booked_ok");
        frame(&ctx, &mut view, &mut state, vec![]);
        assert!(state.flight.booked.is_none());
        // A return flight before departure cannot be booked.
        state.flight.one_way = false;
        frame(&ctx, &mut view, &mut state, vec![]);
        type_into(&ctx, &mut view, &mut state, "flight.return", "23.12.2026");
        let texts = frame(&ctx, &mut view, &mut state, vec![key(egui::Key::Tab)]);
        assert!(shows(&texts, "The return flight is before departure"));
        assert!(!state.flight.can_book());
        type_into(&ctx, &mut view, &mut state, "flight.return", "31.12.2026");
        click(&ctx, &mut view, &mut state, "flight.book");
        frame(&ctx, &mut view, &mut state, vec![]);
        assert_eq!(
            state.flight.booked.as_deref(),
            Some("You have booked a return flight from 24.12.2026 to 31.12.2026.")
        );
        assert!(view.last_error().is_none());
    }

    #[test]
    fn the_timer_stops_at_the_duration_and_resets() {
        let (ctx, mut view, mut state) = setup(Task::Timer);
        let t = &mut state.timer;
        t.tick(0.0);
        assert!(t.tick(4.0));
        assert_eq!(t.elapsed, 4.0);
        assert!(!t.tick(20.0), "it stops at the duration");
        assert_eq!(t.elapsed, 10.0);
        click(&ctx, &mut view, &mut state, "timer.reset_timer");
        assert_eq!(state.timer.elapsed, 0.0);
    }

    #[test]
    fn crud_filters_selects_creates_updates_and_deletes() {
        let (ctx, mut view, mut state) = setup(Task::Crud);
        type_into(&ctx, &mut view, &mut state, "crud.name", "Ada");
        type_into(&ctx, &mut view, &mut state, "crud.surname", "Lovelace");
        click(&ctx, &mut view, &mut state, "crud.create");
        assert_eq!(state.crud.people.len(), 4);
        assert_eq!(state.crud.selected, Some(4));
        // Filter by surname prefix, then update the selected person.
        type_into(&ctx, &mut view, &mut state, "crud.prefix", "lo");
        assert_eq!(state.crud.selected(), Some(4));
        type_into(&ctx, &mut view, &mut state, "crud.name", "Augusta");
        click(&ctx, &mut view, &mut state, "crud.update");
        assert_eq!(state.crud.people[3].name, "Augusta");
        // A selection hidden by the filter cannot be deleted.
        type_into(&ctx, &mut view, &mut state, "crud.prefix", "M");
        assert_eq!(state.crud.selected(), None);
        type_into(&ctx, &mut view, &mut state, "crud.prefix", "");
        click(&ctx, &mut view, &mut state, "crud.delete");
        assert_eq!(state.crud.people.len(), 3);
        assert!(view.last_error().is_none());
    }

    #[test]
    fn circles_are_added_adjusted_and_undone() {
        let (ctx, mut view, mut state) = setup(Task::Circles);
        let canvas = view.response("circles.canvas").unwrap().rect;
        let at = canvas.min + egui::vec2(100.0, 100.0);
        click_at(&ctx, &mut view, &mut state, at, PointerButton::Primary);
        assert_eq!(state.circles.circles.len(), 1);
        // A click on the circle adds nothing.
        click_at(&ctx, &mut view, &mut state, at, PointerButton::Primary);
        assert_eq!(state.circles.circles.len(), 1);
        // Right-click opens the menu; its item opens the dialog.
        click_at(&ctx, &mut view, &mut state, at, PointerButton::Secondary);
        assert_eq!(state.circles.menu, Some(0));
        let texts = frame(&ctx, &mut view, &mut state, vec![]);
        let item = texts
            .iter()
            .find(|(text, _)| text == "Adjust diameter…")
            .expect("the context menu is open")
            .1
            .center();
        click_at(&ctx, &mut view, &mut state, item, PointerButton::Primary);
        frame(&ctx, &mut view, &mut state, vec![]);
        assert!(state.circles.adjusting.is_some());
        // The dialog's slider writes the diameter; closing records one undo step.
        state.circles.circles[0].diameter = 80.0;
        click(&ctx, &mut view, &mut state, "circles.adjust_done");
        frame(&ctx, &mut view, &mut state, vec![]);
        assert!(state.circles.adjusting.is_none());
        assert_eq!(state.circles.undo.len(), 2);
        click(&ctx, &mut view, &mut state, "circles.undo");
        assert_eq!(state.circles.circles[0].diameter, Circles::DIAMETER);
        click(&ctx, &mut view, &mut state, "circles.undo");
        assert!(state.circles.circles.is_empty());
        click(&ctx, &mut view, &mut state, "circles.redo");
        click(&ctx, &mut view, &mut state, "circles.redo");
        assert_eq!(state.circles.circles[0].diameter, 80.0);
        assert!(view.last_error().is_none());
    }
}
