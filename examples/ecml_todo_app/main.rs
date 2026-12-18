//! A TodoMVC-style application: the acceptance example for ECML lists (`e-for`).
use egui_component::{
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    ecml,
    font::manager::FontManager,
    theme::UiTheme,
};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Filter {
    #[default]
    All,
    Active,
    Completed,
}
impl Filter {
    const ALL: [Self; 3] = [Self::All, Self::Active, Self::Completed];
    fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Active => "active",
            Self::Completed => "completed",
        }
    }
    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }
    fn shows(self, todo: &Todo) -> bool {
        match self {
            Self::All => true,
            Self::Active => !todo.done,
            Self::Completed => todo.done,
        }
    }
}
struct Todo {
    id: u64,
    title: String,
    done: bool,
    /// While editing, the title being typed; `None` when not editing.
    editing: Option<String>,
}
#[derive(Default)]
pub(crate) struct State {
    todos: Vec<Todo>,
    next_id: u64,
    draft: String,
    filter: Filter,
    /// Flipped by the template's theme button; the host sets egui's dark or light mode from it.
    dark: bool,
}
impl State {
    fn add(&mut self, title: &str) {
        self.next_id += 1;
        self.todos.push(Todo {
            id: self.next_id,
            title: title.into(),
            done: false,
            editing: None,
        });
    }
    /// Starts editing one todo; any other edit in progress is saved first.
    fn edit(&mut self, id: u64) {
        let others: Vec<_> = self
            .todos
            .iter()
            .filter(|t| t.id != id && t.editing.is_some())
            .map(|t| t.id)
            .collect();
        others.into_iter().for_each(|other| self.save(other));
        if let Some(todo) = self.todos.iter_mut().find(|t| t.id == id) {
            todo.editing = Some(todo.title.clone());
        }
    }
    /// Saves the trimmed title; an empty title deletes the todo, as in TodoMVC.
    fn save(&mut self, id: u64) {
        let Some(todo) = self.todos.iter_mut().find(|t| t.id == id) else {
            return;
        };
        let Some(title) = todo.editing.take() else {
            return;
        };
        match title.trim() {
            "" => self.todos.retain(|t| t.id != id),
            title => todo.title = title.to_owned(),
        }
    }
}

pub(crate) fn builder() -> ecml::Builder<State> {
    use egui_component::icon::lucide;
    let count = |s: &State, done: bool| s.todos.iter().filter(|t| t.done == done).count();
    ecml::View::<State>::builder()
        .model("draft", |s| s.draft.clone(), |s, value| s.draft = value)
        // The segmented control writes the chosen value; Rust maps it to its filter.
        .model(
            "filter",
            |s| s.filter.name().to_owned(),
            |s, value| s.filter = Filter::from_name(&value).unwrap_or_default(),
        )
        .bind("dark", |s| s.dark)
        .on("toggle_dark", |s| s.dark = !s.dark)
        // Icons are values the template picks by name.
        .bind("sun", |_| lucide::SUN)
        .bind("moon", |_| lucide::MOON)
        .bind("plus", |_| lucide::PLUS)
        .bind("pencil", |_| lucide::PENCIL)
        .bind("trash", |_| lucide::TRASH)
        .bind("square_check", |_| lucide::SQUARE_CHECK)
        .bind("can_add", |s| !s.draft.trim().is_empty())
        .bind("has_todos", |s| !s.todos.is_empty())
        .bind("total", |s| s.todos.len() as i64)
        .bind("remaining", move |s| count(s, false) as i64)
        .bind("done", move |s| count(s, true) as i64)
        .bind("done_ratio", move |s| {
            count(s, true) as f32 / s.todos.len().max(1) as f32
        })
        .bind("summary", move |s| match s.todos.len() {
            0 => "Nothing planned yet".to_owned(),
            _ => format!("{} left · {} done", count(s, false), count(s, true)),
        })
        .bind("remaining_text", move |s| match count(s, false) {
            1 => "1 item left".to_owned(),
            n => format!("{n} items left"),
        })
        .bind("any_done", |s| s.todos.iter().any(|t| t.done))
        // A computed model: checked when every todo is done; setting it sets them all.
        .model(
            "all_done",
            |s| s.todos.iter().all(|t| t.done),
            |s, value| s.todos.iter_mut().for_each(|t| t.done = value),
        )
        .bind("some_done", move |s| {
            let done = count(s, true);
            done > 0 && done < s.todos.len()
        })
        // Enter in the entry field and the Add button both add the draft.
        .on("add", |s| {
            let title = std::mem::take(&mut s.draft);
            if !title.trim().is_empty() {
                s.add(title.trim());
            }
        })
        .on("clear_completed", |s| s.todos.retain(|t| !t.done))
        // Rust filters the rows; the template sees only these row registrations.
        // Rows are found by id, never by position.
        .list(
            "todos",
            |s| Box::new(s.todos.iter().filter(move |t| s.filter.shows(t))),
            |s, id| s.todos.iter_mut().find(|t| t.id == *id),
            |t| t.id,
            |row| {
                row.model("done", |t| t.done, |t, value| t.done = value)
                    .bind("title", |_, t| t.title.clone())
                    .bind("editing", |_, t| t.editing.is_some())
                    .model(
                        "draft",
                        |t| t.editing.clone().unwrap_or_else(|| t.title.clone()),
                        |t, value| t.editing = Some(value),
                    )
                    .on("edit", |s, id| s.edit(*id))
                    .on("save", |s, id| s.save(*id))
                    .on("cancel", |s, id| {
                        if let Some(t) = s.todos.iter_mut().find(|t| t.id == *id) {
                            t.editing = None;
                        }
                    })
                    .on("remove", |s, id| s.todos.retain(|t| t.id != *id))
            },
        )
}

struct App {
    state: State,
    view: ecml::View<State>,
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        FONT_MANAGER.apply(ui.ctx());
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
            // ECML layouts do not scroll; the host decides where scrolling happens.
            egui::ScrollArea::vertical().show(ui, |ui| {
                self.view.show(ui, &mut self.state);
            });
        });
    }
}
/// Noto Sans CJK, a variable collection: one file draws every weight of Latin, Chinese,
/// Japanese and Korean text. Its faces are regions' glyph shapes: 0 JP, 1 KR, 2 SC, 3 TC,
/// 4 HK. A Japanese UI would register face 0; faces registered from one `data` share it.
fn load_fonts() -> anyhow::Result<()> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/assets/NotoSansCJK-VF.otf.ttc"
    );
    let data = FontManager::read_file(path)?;
    FONT_MANAGER.load_from_bytes(DEFAULT_FONT_FAMILY_ALIAS, data, 2)?;
    Ok(())
}

fn main() -> eframe::Result {
    if let Err(error) = load_fonts() {
        eprintln!("Using egui's default fonts: {error}");
    }
    let view = builder()
        .load(ecml::source!("examples/ecml_todo_app/todos.ecml"))
        .expect("initial ECML template must be valid");
    let mut state = State {
        dark: true,
        ..Default::default()
    };
    for title in ["Try ECML", "Edit todos.ecml while this runs", "Ship it"] {
        state.add(title);
    }
    state.todos[0].done = true;
    let app = App { state, view };
    eframe::run_native(
        "ECML todos — edit examples/ecml_todo_app/todos.ecml",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([640.0, 820.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
            egui_component::set_theme(&cc.egui_ctx, theme);
            // The icons are SVGs from `include_image!`; egui needs a loader to decode them.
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
    ) {
        // A frame and its follow-up pass, as egui does after an interaction.
        for events in [events, vec![]] {
            ctx.run_ui(
                RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        Pos2::ZERO,
                        egui::vec2(640.0, 820.0),
                    )),
                    ..Default::default()
                },
                |ui| view.show(ui, state),
            )
            .drop_without_applying_deltas();
        }
    }
    fn click(ctx: &egui::Context, view: &mut ecml::View<State>, state: &mut State, id: &str) {
        let response = view.response(id).unwrap();
        assert!(
            ctx.content_rect().contains_rect(response.rect),
            "{id} is outside the window"
        );
        click_at(ctx, view, state, response.rect.center());
    }
    fn click_at(ctx: &egui::Context, view: &mut ecml::View<State>, state: &mut State, pos: Pos2) {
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
            );
        }
    }

    /// The template and the files it imports, without the file watcher.
    fn inline_source() -> ecml::Source {
        ecml::Source::inline("todos.ecml", include_str!("todos.ecml"))
            .with_import("panel.ecml", include_str!("panel.ecml"))
            .with_import("todo_row.ecml", include_str!("todo_row.ecml"))
            .with_import("empty_state.ecml", include_str!("empty_state.ecml"))
    }

    #[test]
    fn add_complete_filter_and_clear_todos() {
        let ctx = egui::Context::default();
        let mut view = builder().load(inline_source()).unwrap();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![]);
        // With no todos the list and footer are hidden.
        assert!(view.response("filter").is_none());
        // An empty draft cannot be added.
        click(&ctx, &mut view, &mut state, "add");
        assert!(state.todos.is_empty());
        for title in ["milk", "eggs"] {
            view.response("draft").unwrap().request_focus();
            frame(&ctx, &mut view, &mut state, vec![Event::Text(title.into())]);
            click(&ctx, &mut view, &mut state, "add");
        }
        assert_eq!(titles(&state), ["milk", "eggs"]);
        assert!(state.draft.is_empty());
        assert!(view.response("filter").is_some());
        // "Clear completed" appears only once something is done.
        assert!(view.response("clear").is_none());

        state.todos[0].done = true;
        frame(&ctx, &mut view, &mut state, vec![]);
        // The last choice, Completed, sits at the right end of the filter.
        let filter = view.response("filter").unwrap().rect;
        click_at(
            &ctx,
            &mut view,
            &mut state,
            filter.right_center() - egui::vec2(8.0, 0.0),
        );
        assert!(state.filter == Filter::Completed);
        click(&ctx, &mut view, &mut state, "clear");
        assert_eq!(titles(&state), ["eggs"]);
        // Mark all: with some done it is indeterminate and completes the rest;
        // with all done it clears them all.
        state.filter = Filter::All;
        state.add("ham");
        state.todos[0].done = true;
        frame(&ctx, &mut view, &mut state, vec![]);
        click(&ctx, &mut view, &mut state, "toggle_all");
        assert!(state.todos.iter().all(|t| t.done));
        click(&ctx, &mut view, &mut state, "toggle_all");
        assert!(state.todos.iter().all(|t| !t.done));
        click(&ctx, &mut view, &mut state, "toggle_all");
        click(&ctx, &mut view, &mut state, "clear");
        assert!(state.todos.is_empty());
        // With no todos the filter is hidden and the empty state shows.
        assert!(view.response("filter").is_none());
        assert!(view.last_error().is_none());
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
    fn titles(state: &State) -> Vec<&str> {
        state.todos.iter().map(|t| t.title.as_str()).collect()
    }

    #[test]
    fn enter_adds_and_edits_save_on_enter_or_blur_and_cancel_on_escape() {
        let ctx = egui::Context::default();
        let mut view = builder().load(inline_source()).unwrap();
        let mut state = State::default();
        frame(&ctx, &mut view, &mut state, vec![]);
        // The entry field is focused on start and stays focused after Enter.
        assert!(view.response("draft").unwrap().has_focus());
        for title in ["milk", "eggs"] {
            let events = vec![Event::Text(title.into()), key(egui::Key::Enter)];
            frame(&ctx, &mut view, &mut state, events);
            assert!(view.response("draft").unwrap().has_focus());
        }
        assert_eq!(titles(&state), ["milk", "eggs"]);
        // Edit (what the Edit button runs): the edit field takes focus as it appears.
        state.edit(1);
        frame(&ctx, &mut view, &mut state, vec![]);
        assert!(!view.response("draft").unwrap().has_focus());
        let events = vec![Event::Text("!".into()), key(egui::Key::Enter)];
        frame(&ctx, &mut view, &mut state, events);
        assert_eq!(titles(&state), ["milk!", "eggs"]);
        assert!(state.todos[0].editing.is_none());
        // Escape cancels.
        state.edit(2);
        frame(&ctx, &mut view, &mut state, vec![]);
        frame(&ctx, &mut view, &mut state, vec![Event::Text("x".into())]);
        frame(&ctx, &mut view, &mut state, vec![key(egui::Key::Escape)]);
        assert_eq!(titles(&state), ["milk!", "eggs"]);
        assert!(state.todos[1].editing.is_none());
        // Leaving the field saves.
        state.edit(1);
        frame(&ctx, &mut view, &mut state, vec![]);
        frame(&ctx, &mut view, &mut state, vec![Event::Text("?".into())]);
        click(&ctx, &mut view, &mut state, "draft");
        assert_eq!(titles(&state), ["milk!?", "eggs"]);
        assert!(state.todos.iter().all(|t| t.editing.is_none()));
        // Saving an empty title deletes the todo.
        state.edit(2);
        state.todos[1].editing = Some("  ".into());
        frame(&ctx, &mut view, &mut state, vec![]);
        frame(&ctx, &mut view, &mut state, vec![key(egui::Key::Enter)]);
        assert_eq!(titles(&state), ["milk!?"]);
        assert!(view.last_error().is_none());
    }

    #[test]
    fn the_theme_button_flips_dark_mode_for_the_host() {
        let ctx = egui::Context::default();
        let mut view = builder().load(inline_source()).unwrap();
        let mut state = State {
            dark: true,
            ..Default::default()
        };
        frame(&ctx, &mut view, &mut state, vec![]);
        click(&ctx, &mut view, &mut state, "theme");
        assert!(!state.dark, "the host now sets light mode");
        click(&ctx, &mut view, &mut state, "theme");
        assert!(state.dark);
    }
}
