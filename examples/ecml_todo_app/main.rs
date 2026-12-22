//! A TodoMVC-style application: the acceptance example for ECML lists (`e-for`).
use egui_component::{ecml, icon::lucide, theme::UiTheme};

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
#[derive(ecml::Bind)]
struct Todo {
    #[key]
    id: u64,
    #[bind]
    title: String,
    #[model]
    done: bool,
    /// While editing, the title being typed; `None` when not editing.
    editing: Option<String>,
}
/// In a row type's methods, `self` is the row.
#[ecml::bind]
impl Todo {
    #[bind]
    fn editing(&self) -> bool {
        self.editing.is_some()
    }
    #[model(set = Self::set_draft)]
    fn draft(&self) -> String {
        self.editing.clone().unwrap_or_else(|| self.title.clone())
    }
    fn set_draft(&mut self, draft: String) {
        self.editing = Some(draft);
    }
    #[on]
    fn cancel(&mut self) {
        self.editing = None;
    }
}
/// The template sees only the marked fields and methods, and these icons.
#[derive(Default, ecml::Bind)]
#[bind(
    sun = lucide::SUN,
    moon = lucide::MOON,
    plus = lucide::PLUS,
    pencil = lucide::PENCIL,
    trash = lucide::TRASH,
    square_check = lucide::SQUARE_CHECK
)]
pub(crate) struct State {
    // Rust filters the rows, and finds them by key, never by position.
    #[list(filter = Self::shows)]
    todos: Vec<Todo>,
    next_id: u64,
    #[model]
    draft: String,
    filter: Filter,
    /// Flipped by the template's theme button; the host sets egui's dark or light mode from it.
    #[bind]
    dark: bool,
}
#[ecml::bind]
impl State {
    fn shows(&self, todo: &Todo) -> bool {
        self.filter.shows(todo)
    }
    // The segmented control writes the chosen value; Rust maps it to its filter.
    #[model("filter", set = Self::set_filter)]
    fn filter_name(&self) -> String {
        self.filter.name().to_owned()
    }
    fn set_filter(&mut self, name: String) {
        self.filter = Filter::from_name(&name).unwrap_or_default();
    }
    #[on]
    fn toggle_dark(&mut self) {
        self.dark = !self.dark;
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
    #[bind]
    fn has_todos(&self) -> bool {
        self.total() > 0
    }
    #[bind]
    fn any_done(&self) -> bool {
        self.done() > 0
    }
    #[bind]
    fn some_done(&self) -> bool {
        self.any_done() && !self.all_done()
    }
    // A computed model: checked when every todo is done; setting it sets them all.
    #[model(set = Self::set_all_done)]
    fn all_done(&self) -> bool {
        self.todos.iter().all(|t| t.done)
    }
    fn set_all_done(&mut self, done: bool) {
        self.todos.iter_mut().for_each(|t| t.done = done);
    }
    #[bind]
    fn done_ratio(&self) -> f32 {
        self.done() as f32 / self.total().max(1) as f32
    }
    #[bind]
    fn summary(&self) -> String {
        match self.has_todos() {
            false => "Nothing planned yet".to_owned(),
            true => format!("{} left · {} done", self.remaining(), self.done()),
        }
    }
    #[bind]
    fn remaining_text(&self) -> String {
        match self.remaining() {
            1 => "1 item left".to_owned(),
            n => format!("{n} items left"),
        }
    }

    #[bind]
    fn can_add(&self) -> bool {
        !self.draft.trim().is_empty()
    }
    /// Enter in the entry field and the Add button both add the draft.
    #[on("add")]
    fn add_draft(&mut self) {
        let title = std::mem::take(&mut self.draft);
        if !title.trim().is_empty() {
            self.add(title.trim());
        }
    }
    #[on]
    fn clear_completed(&mut self) {
        self.todos.retain(|t| !t.done);
    }
    // Handlers of a row that change more than the row get its key.
    #[on("todos.remove")]
    fn remove(&mut self, id: &u64) {
        self.todos.retain(|t| t.id != *id);
    }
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
    #[on("todos.edit")]
    fn edit(&mut self, id: &u64) {
        let others: Vec<_> = self
            .todos
            .iter()
            .filter(|t| t.id != *id && t.editing.is_some())
            .map(|t| t.id)
            .collect();
        others.into_iter().for_each(|other| self.save(&other));
        if let Some(todo) = self.todos.iter_mut().find(|t| t.id == *id) {
            todo.editing = Some(todo.title.clone());
        }
    }
    /// Saves the trimmed title; an empty title deletes the todo, as in TodoMVC.
    #[on("todos.save")]
    fn save(&mut self, id: &u64) {
        let Some(todo) = self.todos.iter_mut().find(|t| t.id == *id) else {
            return;
        };
        let Some(title) = todo.editing.take() else {
            return;
        };
        match title.trim() {
            "" => self.remove(id),
            title => todo.title = title.to_owned(),
        }
    }
}

pub(crate) fn builder() -> ecml::Builder<State> {
    ecml::View::<State>::builder().derived()
}

struct App {
    state: State,
    view: ecml::View<State>,
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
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
/// 4 HK. A Japanese UI would add face 0.
fn load_fonts(ctx: &egui::Context) -> anyhow::Result<()> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/assets/NotoSansCJK-VF.otf.ttc"
    );
    let face = egui_component::font::FontFace::from_path(path)?.index(2);
    egui_component::font::add(ctx, "Noto Sans CJK", face)?;
    Ok(())
}

fn main() -> eframe::Result {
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
            if let Err(error) = load_fonts(&cc.egui_ctx) {
                eprintln!("Using egui's default fonts: {error}");
            }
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
        state.edit(&1);
        frame(&ctx, &mut view, &mut state, vec![]);
        assert!(!view.response("draft").unwrap().has_focus());
        let events = vec![Event::Text("!".into()), key(egui::Key::Enter)];
        frame(&ctx, &mut view, &mut state, events);
        assert_eq!(titles(&state), ["milk!", "eggs"]);
        assert!(state.todos[0].editing.is_none());
        // Escape cancels.
        state.edit(&2);
        frame(&ctx, &mut view, &mut state, vec![]);
        frame(&ctx, &mut view, &mut state, vec![Event::Text("x".into())]);
        frame(&ctx, &mut view, &mut state, vec![key(egui::Key::Escape)]);
        assert_eq!(titles(&state), ["milk!", "eggs"]);
        assert!(state.todos[1].editing.is_none());
        // Leaving the field saves.
        state.edit(&1);
        frame(&ctx, &mut view, &mut state, vec![]);
        frame(&ctx, &mut view, &mut state, vec![Event::Text("?".into())]);
        click(&ctx, &mut view, &mut state, "draft");
        assert_eq!(titles(&state), ["milk!?", "eggs"]);
        assert!(state.todos.iter().all(|t| t.editing.is_none()));
        // Saving an empty title deletes the todo.
        state.edit(&2);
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
