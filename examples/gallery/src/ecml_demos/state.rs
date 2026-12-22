use egui_component::{ecml, icon::lucide};

/// Application state stays in Rust; templates see only the marked fields and methods, and
/// what [`builder`] registers. Icons are values too: templates choose among them by name.
#[derive(Default, ecml::Bind)]
#[bind(
    heart = lucide::HEART,
    heart_off = lucide::HEART_OFF,
    settings = lucide::SETTINGS,
    plus = lucide::PLUS,
    pencil = lucide::PENCIL,
    trash = lucide::TRASH,
    sun = lucide::SUN,
    moon = lucide::MOON,
    list_checks = lucide::LIST_CHECKS,
    circle = lucide::CIRCLE,
    circle_check = lucide::CIRCLE_CHECK,
    external_link = lucide::EXTERNAL_LINK
)]
pub struct State {
    #[model]
    pub name: String,
    #[bind]
    pub count: i32,
    #[model]
    pub enabled: bool,
    #[list(filter = Self::shows)]
    pub todos: Vec<Todo>,
    pub next_id: u32,
    #[model]
    pub new_title: String,
    #[model]
    pub hide_done: bool,
    #[list]
    pub projects: Vec<Project>,
    #[bind]
    pub last_event: String,
    #[model]
    pub show_focus: bool,
    /// The segmented_control demo's choice: "all", "active" or "completed".
    #[model]
    pub filter: String,
    /// The slider and Rust widget demos' volume, from 0.0 to 1.0.
    #[model]
    pub volume: f32,
    /// The multiline text_edit demo's text.
    #[model]
    pub notes: String,
    /// The select demo's project, by name; `None` until one is chosen.
    #[model("picked_project")]
    pub project: Option<String>,
    /// The dialog and drawer demos' open state; every way of closing writes false.
    #[model]
    pub dialog_open: bool,
    #[model]
    pub drawer_open: bool,
    /// The form demo's drafts and outcome.
    #[model]
    pub email: String,
    #[model]
    pub password: String,
    #[model]
    pub password_again: String,
    #[bind]
    pub form_result: String,
    #[model]
    pub rename_open: bool,
    /// The navigation demo's current page.
    #[model]
    pub page: String,
    /// The virtual_list demo's rows: many more than fit in view.
    pub rows: Vec<u32>,
}
#[derive(ecml::Bind)]
pub struct Project {
    #[key]
    #[bind]
    pub name: String,
    #[list]
    pub tasks: Vec<Todo>,
}
/// In a row type's methods, `self` is the row.
#[ecml::bind]
impl Project {
    #[bind]
    fn open(&self) -> i64 {
        self.tasks.iter().filter(|t| !t.done).count() as i64
    }
    // A handler of a task that changes its project gets the task's key.
    #[on("tasks.remove")]
    fn remove(&mut self, id: &u32) {
        self.tasks.retain(|t| t.id != *id);
    }
}
#[derive(ecml::Bind)]
pub struct Todo {
    #[key]
    pub id: u32,
    #[model]
    pub title: String,
    #[model]
    pub done: bool,
}
/// Read-only values and calculations, validators, and the handlers of events.
#[ecml::bind]
impl State {
    #[bind]
    fn can_increment(&self) -> bool {
        self.enabled && self.count < 10
    }
    #[bind]
    fn has_count(&self) -> bool {
        self.count > 0
    }
    #[bind]
    fn at_limit(&self) -> bool {
        self.count >= 10
    }
    // Numbers keep the type of the egui field they set: a margin is i8.
    #[bind]
    fn indent(&self) -> i8 {
        (self.count * 4).min(40) as i8
    }
    #[on]
    fn increment(&mut self) {
        self.count += 1;
    }
    #[on]
    fn reset(&mut self) {
        self.count = 0;
    }
    #[on]
    fn toggle_enabled(&mut self) {
        self.enabled = !self.enabled;
    }
    #[bind]
    fn volume_percent(&self) -> i32 {
        (self.volume * 100.0).round() as i32
    }
    #[bind]
    fn has_picked_project(&self) -> bool {
        self.project.is_some()
    }
    #[on]
    fn clear_picked_project(&mut self) {
        self.project = None;
    }

    fn shows(&self, todo: &Todo) -> bool {
        !(self.hide_done && todo.done)
    }
    #[bind]
    fn total(&self) -> i64 {
        self.todos.len() as i64
    }
    #[bind]
    fn done(&self) -> i64 {
        self.todos.iter().filter(|t| t.done).count() as i64
    }
    #[bind]
    fn remaining(&self) -> i64 {
        self.total() - self.done()
    }
    // A progress value is an f32 from 0.0 to 1.0; Rust does the division.
    #[bind]
    fn done_ratio(&self) -> f32 {
        self.done() as f32 / self.total().max(1) as f32
    }
    // An Option: None leaves an optional attribute unset.
    #[bind]
    fn next_todo(&self) -> Option<String> {
        let next = self.todos.iter().find(|t| !t.done)?;
        Some(next.title.clone())
    }
    #[bind]
    fn can_add(&self) -> bool {
        !self.new_title.trim().is_empty()
    }
    #[on]
    fn add(&mut self) {
        let title = std::mem::take(&mut self.new_title).trim().to_owned();
        self.next_id += 1;
        self.todos.push(Todo {
            id: self.next_id,
            title,
            done: false,
        });
    }
    // A handler of a row that changes more than the row gets the row's key.
    #[on("todos.remove")]
    fn remove_todo(&mut self, id: &u32) {
        self.todos.retain(|t| t.id != *id);
    }
    #[on("projects.add")]
    fn add_task(&mut self, name: &String) {
        self.next_id += 1;
        let id = self.next_id;
        if let Some(project) = self.projects.iter_mut().find(|p| p.name == *name) {
            project.tasks.push(Todo {
                id,
                title: "New task".into(),
                done: false,
            });
        }
    }

    // Text input events: one fires per focus loss.
    #[on]
    fn submitted(&mut self) {
        self.last_event = format!("Submitted \"{}\"", self.name);
    }
    #[on]
    fn cancelled(&mut self) {
        self.last_event = "Cancelled with Escape".into();
    }
    #[on]
    fn blurred(&mut self) {
        self.last_event = "Left the field".into();
    }

    // The form demo: the models are the draft, and validators return the field's error.
    #[validator]
    fn email_valid(&self) -> Result<(), String> {
        check(self.email.contains('@'), "Enter an email address")
    }
    #[validator]
    fn password_long(&self) -> Result<(), String> {
        check(
            self.password.chars().count() >= 8,
            "Use at least 8 characters",
        )
    }
    #[validator]
    fn passwords_match(&self) -> Result<(), String> {
        check(self.password_again == self.password, "The passwords differ")
    }
    #[validator]
    fn name_required(&self) -> Result<(), String> {
        check(!self.name.trim().is_empty(), "Name is required")
    }
    #[on]
    fn sign_up(&mut self) {
        self.form_result = format!("Signed up as {}", self.email);
    }
    // The state is the draft, so a reset restores it in Rust.
    #[on]
    fn clear_signup(&mut self) {
        self.email.clear();
        self.password.clear();
        self.password_again.clear();
        self.form_result.clear();
    }
    #[on]
    fn open_rename(&mut self) {
        self.rename_open = true;
    }
    #[on]
    fn rename(&mut self) {
        self.form_result = format!("Renamed to {}", self.name);
        self.rename_open = false;
    }
    #[on]
    fn open_dialog(&mut self) {
        self.dialog_open = true;
    }
    #[on]
    fn open_drawer(&mut self) {
        self.drawer_open = true;
    }
    #[on]
    fn reset_and_close(&mut self) {
        self.count = 0;
        self.dialog_open = false;
    }
}
fn check(ok: bool, error: &str) -> Result<(), String> {
    if ok { Ok(()) } else { Err(error.into()) }
}

pub fn builder() -> ecml::Builder<State> {
    ecml::View::<State>::builder()
        .derived()
        // A Rust widget: egui code drawn as <x-volume>. It reads state and queues changes.
        .widget("volume", |w| {
            w.show(|ui, cx| {
                let mut volume = cx.state().volume;
                let response =
                    ui.add(eframe::egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false));
                if response.changed() {
                    cx.update(move |s| s.volume = volume);
                }
                response
            })
        })
        // A container widget: Rust draws the frame and places the template's slot content.
        .widget("group", |w| {
            w.prop::<Option<String>>("title")
                .slots(["default"])
                .show(|ui, cx| {
                    eframe::egui::Frame::group(ui.style())
                        .show(ui, |ui| {
                            if let Some(title) = cx.prop::<Option<String>>("title") {
                                ui.strong(title);
                            }
                            cx.slot("default", ui);
                        })
                        .response
                })
        })
        // Ten thousand rows for the virtual_list demo; only those in view are drawn. They
        // are plain numbers, so the list says how to read, find and key them itself.
        .list(
            "rows",
            |s| Box::new(s.rows.iter()),
            |s, n| s.rows.iter_mut().find(|r| **r == *n),
            |n| *n,
            |row| {
                row.bind("number", |_, n| *n as i64)
                    .bind("detailed", |_, n| n % 4 == 0)
            },
        )
}

/// The state the examples start from: a few todos and projects, and many rows.
pub fn initial() -> State {
    State {
        enabled: true,
        page: "introduction".into(),
        todos: ["Read the ECML guide", "Try e-for", "Hide done rows"]
            .into_iter()
            .zip(1..)
            .map(|(title, id)| Todo {
                id,
                title: title.into(),
                done: id == 1,
            })
            .collect(),
        projects: [
            ("Website", &["Draft copy", "Pick a font"][..]),
            ("Release", &["Tag v1"][..]),
        ]
        .into_iter()
        .zip(0..)
        .map(|((name, tasks), p)| Project {
            name: name.into(),
            tasks: tasks
                .iter()
                .zip(0..)
                .map(|(title, t)| Todo {
                    id: 100 + p * 10 + t,
                    title: (*title).into(),
                    done: false,
                })
                .collect(),
        })
        .collect(),
        rows: (1..=10_000).collect(),
        next_id: 200,
        filter: "all".into(),
        ..Default::default()
    }
}
