use egui_component::ecml;

/// Application state stays in Rust; templates only see what is registered.
#[derive(Default)]
pub struct State {
    pub name: String,
    pub count: i32,
    pub enabled: bool,
    pub todos: Vec<Todo>,
    pub next_id: u32,
    pub new_title: String,
    pub hide_done: bool,
    pub projects: Vec<Project>,
    pub last_event: String,
    pub show_focus: bool,
    /// The segmented_control demo's choice: "all", "active" or "completed".
    pub filter: String,
    /// The slider and Rust widget demos' volume, from 0.0 to 1.0.
    pub volume: f32,
    /// The multiline text_edit demo's text.
    pub notes: String,
    /// The select demo's project, by name; `None` until one is chosen.
    pub project: Option<String>,
    /// The dialog and drawer demos' open state.
    pub dialog_open: bool,
    pub drawer_open: bool,
    /// The form demo's drafts and outcome.
    pub email: String,
    pub password: String,
    pub password_again: String,
    pub form_result: String,
    pub rename_open: bool,
    /// The navigation demo's current page.
    pub page: String,
    /// The virtual_list demo's rows: many more than fit in view.
    pub rows: Vec<u32>,
}
pub struct Project {
    pub name: String,
    pub tasks: Vec<Todo>,
}
pub struct Todo {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

pub fn builder() -> ecml::Builder<State> {
    ecml::View::<State>::builder()
        // Readable and writable: e-model, interpolation, :disabled.
        .model("name", |s| s.name.clone(), |s, value| s.name = value)
        .model("page", |s| s.page.clone(), |s, value| s.page = value)
        .model("enabled", |s| s.enabled, |s, value| s.enabled = value)
        .model(
            "new_title",
            |s| s.new_title.clone(),
            |s, value| s.new_title = value,
        )
        .model("hide_done", |s| s.hide_done, |s, value| s.hide_done = value)
        .model(
            "show_focus",
            |s| s.show_focus,
            |s, value| s.show_focus = value,
        )
        // A segmented_control writes the value of the chosen <choice>.
        .model("filter", |s| s.filter.clone(), |s, value| s.filter = value)
        // A slider writes an f32 model.
        .model("volume", |s| s.volume, |s, value| s.volume = value)
        .model("notes", |s| s.notes.clone(), |s, value| s.notes = value)
        // A select also takes an Option<String> model: None shows the placeholder.
        .model(
            "picked_project",
            |s| s.project.clone(),
            |s, value| s.project = value,
        )
        .bind("has_picked_project", |s| s.project.is_some())
        // A dialog or drawer opens with a bool model; every way of closing writes false.
        .model(
            "dialog_open",
            |s| s.dialog_open,
            |s, value| s.dialog_open = value,
        )
        .model(
            "drawer_open",
            |s| s.drawer_open,
            |s, value| s.drawer_open = value,
        )
        // The form demo: models are the draft, validators return the field's error.
        .model("email", |s| s.email.clone(), |s, value| s.email = value)
        .model(
            "password",
            |s| s.password.clone(),
            |s, value| s.password = value,
        )
        .model(
            "password_again",
            |s| s.password_again.clone(),
            |s, value| s.password_again = value,
        )
        .model(
            "rename_open",
            |s| s.rename_open,
            |s, value| s.rename_open = value,
        )
        .bind("form_result", |s| s.form_result.clone())
        .validator("email_valid", |s| {
            if s.email.contains('@') {
                Ok(())
            } else {
                Err("Enter an email address".into())
            }
        })
        .validator("password_long", |s| {
            if s.password.chars().count() >= 8 {
                Ok(())
            } else {
                Err("Use at least 8 characters".into())
            }
        })
        .validator("passwords_match", |s| {
            if s.password_again == s.password {
                Ok(())
            } else {
                Err("The passwords differ".into())
            }
        })
        .validator("name_required", |s| {
            if s.name.trim().is_empty() {
                Err("Name is required".into())
            } else {
                Ok(())
            }
        })
        .on("sign_up", |s| {
            s.form_result = format!("Signed up as {}", s.email)
        })
        // The state is the draft, so a reset restores it in Rust.
        .on("clear_signup", |s| {
            s.email.clear();
            s.password.clear();
            s.password_again.clear();
            s.form_result.clear();
        })
        .on("open_rename", |s| s.rename_open = true)
        .on("rename", |s| {
            s.form_result = format!("Renamed to {}", s.name);
            s.rename_open = false;
        })
        .on("open_dialog", |s| s.dialog_open = true)
        .on("open_drawer", |s| s.drawer_open = true)
        .on("reset_and_close", |s| {
            s.count = 0;
            s.dialog_open = false;
        })
        // Read-only values and calculations.
        .bind("count", |s| s.count)
        // Icons are values too; templates choose among them by name.
        .bind("heart", |_| egui_component::icon::lucide::HEART)
        .bind("heart_off", |_| egui_component::icon::lucide::HEART_OFF)
        .bind("settings", |_| egui_component::icon::lucide::SETTINGS)
        .bind("plus", |_| egui_component::icon::lucide::PLUS)
        .bind("pencil", |_| egui_component::icon::lucide::PENCIL)
        .bind("trash", |_| egui_component::icon::lucide::TRASH)
        .bind("sun", |_| egui_component::icon::lucide::SUN)
        .bind("moon", |_| egui_component::icon::lucide::MOON)
        .bind("list_checks", |_| egui_component::icon::lucide::LIST_CHECKS)
        .bind("circle", |_| egui_component::icon::lucide::CIRCLE)
        .bind("circle_check", |_| {
            egui_component::icon::lucide::CIRCLE_CHECK
        })
        .bind("external_link", |_| {
            egui_component::icon::lucide::EXTERNAL_LINK
        })
        .bind("can_increment", |s| s.enabled && s.count < 10)
        .bind("has_count", |s| s.count > 0)
        .bind("at_limit", |s| s.count >= 10)
        // Numbers keep the type of the egui field they set: a margin is i8.
        .bind("indent", |s| (s.count * 4).min(40) as i8)
        .bind("last_event", |s| s.last_event.clone())
        .bind("can_add", |s| !s.new_title.trim().is_empty())
        .bind("remaining", |s| {
            s.todos.iter().filter(|t| !t.done).count() as i64
        })
        .bind("done", |s| s.todos.iter().filter(|t| t.done).count() as i64)
        .bind("total", |s| s.todos.len() as i64)
        // A progress value is an f32 from 0.0 to 1.0; Rust does the division.
        .bind("done_ratio", |s| {
            let done = s.todos.iter().filter(|t| t.done).count();
            done as f32 / s.todos.len().max(1) as f32
        })
        // An Option binding: None leaves an optional attribute unset.
        .bind("next_todo", |s| {
            s.todos.iter().find(|t| !t.done).map(|t| t.title.clone())
        })
        .bind("volume_percent", |s| (s.volume * 100.0).round() as i32)
        // Handlers for @click.
        .on("increment", |s| s.count += 1)
        .on("reset", |s| s.count = 0)
        .on("clear_picked_project", |s| s.project = None)
        .on("toggle_enabled", |s| s.enabled = !s.enabled)
        // Text input events: one fires per focus loss.
        .on("submitted", |s| {
            s.last_event = format!("Submitted \"{}\"", s.name)
        })
        .on("cancelled", |s| {
            s.last_event = "Cancelled with Escape".into()
        })
        .on("blurred", |s| s.last_event = "Left the field".into())
        .on("add", |s| {
            let title = std::mem::take(&mut s.new_title).trim().to_owned();
            s.next_id += 1;
            s.todos.push(Todo {
                id: s.next_id,
                title,
                done: false,
            });
        })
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
        // A list for e-for: rows to show, lookup by key, the key, and row registrations.
        .list(
            "todos",
            |s| Box::new(s.todos.iter().filter(move |t| !(s.hide_done && t.done))),
            |s, id| s.todos.iter_mut().find(|t| t.id == *id),
            |t| t.id,
            |row| {
                row.model("done", |t| t.done, |t, value| t.done = value)
                    .model("title", |t| t.title.clone(), |t, value| t.title = value)
                    .on("remove", |s, id| s.todos.retain(|t| t.id != *id))
            },
        )
        // Ten thousand rows for the virtual_list demo; only those in view are drawn.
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
        // Nested lists: each project row registers a child list of its tasks.
        .list(
            "projects",
            |s| Box::new(s.projects.iter()),
            |s, name| s.projects.iter_mut().find(|p| p.name == *name),
            |p| p.name.clone(),
            |project| {
                project
                    .bind("name", |_, p| p.name.clone())
                    .bind("open", |_, p| {
                        p.tasks.iter().filter(|t| !t.done).count() as i64
                    })
                    .on("add", |s, name| {
                        s.next_id += 1;
                        let id = s.next_id;
                        if let Some(p) = s.projects.iter_mut().find(|p| p.name == *name) {
                            p.tasks.push(Todo {
                                id,
                                title: "New task".into(),
                                done: false,
                            });
                        }
                    })
                    .list(
                        "tasks",
                        |_, p| Box::new(p.tasks.iter()),
                        |p, id| p.tasks.iter_mut().find(|t| t.id == *id),
                        |t| t.id,
                        |task| {
                            task.model("done", |t| t.done, |t, value| t.done = value)
                                .model("title", |t| t.title.clone(), |t, value| t.title = value)
                                // Child rows receive the key path: (project name, task id).
                                .on("remove", |s, (name, id)| {
                                    if let Some(p) = s.projects.iter_mut().find(|p| p.name == *name)
                                    {
                                        p.tasks.retain(|t| t.id != *id);
                                    }
                                })
                        },
                    )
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
