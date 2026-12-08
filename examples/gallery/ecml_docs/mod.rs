//! Live, editable ECML demos for the gallery's ECML documentation page.
//! Each template file is both the shown source and the rendered demo.
mod state;

use crate::{i18n::Locale, routes::EcmlTopic};
use eframe::egui;
use egui_component::{
    components::{button, card, scroll_area, text, text_edit},
    ecml,
    theme::Theme,
};

const STATE_SOURCE: &str = include_str!("state.rs");
/// The widget registrations, as `state.rs` writes them.
const WIDGETS_SOURCE: &str = "// A leaf widget: Rust draws an egui Slider and returns its Response.\n.widget(\"volume\", |w| {\n    w.show(|ui, cx| {\n        // State is read-only here; changes are queued with cx.update.\n        let mut volume = cx.state().volume;\n        let response = ui.add(egui::Slider::new(&mut volume, 0.0..=1.0).show_value(false));\n        if response.changed() {\n            cx.update(move |s| s.volume = volume);\n        }\n        response\n    })\n})\n// A container: Rust draws the frame and places the template's slot content.\n.widget(\"group\", |w| {\n    w.prop::<Option<String>>(\"title\")\n        .slots([\"default\"])\n        .show(|ui, cx| {\n            egui::Frame::group(ui.style())\n                .show(ui, |ui| {\n                    if let Some(title) = cx.prop::<Option<String>>(\"title\") {\n                        ui.strong(title);\n                    }\n                    cx.slot(\"default\", ui);\n                })\n                .response\n        })\n})";

/// The code shown on a topic page, as `(language, source)`.
pub fn example(topic: EcmlTopic) -> Option<(&'static str, &'static str)> {
    Some(match topic {
        EcmlTopic::Bindings => ("rs", STATE_SOURCE),
        EcmlTopic::Syntax => (
            "ecml",
            "<layout item_spacing.y=\"8.0\">\n    <!-- one root, quoted values, closed tags -->\n    <text size=\"heading\">Title</text>\n    <text_edit id=\"name\" e-model=\"name\" />\n    <button :disabled=\"!can_save\" @click=\"save\">Save &amp; close</button>\n</layout>",
        ),
        EcmlTopic::Sources => (
            "rs",
            "// Debug native: file + hot reload. Release and WASM: embedded.\nlet source = ecml::source!(\"ui/form.ecml\");\n// Explicit overrides:\nlet source = ecml::Source::inline(\"form.ecml\", text);\nlet source = ecml::Source::file(\"ui/form.ecml\"); // native only\n// Queue a replacement for the next frame:\nview.replace(new_text);",
        ),
        EcmlTopic::Diagnostics => (
            "rs",
            "let view = builder\n    .error_window(false) // show errors in your own UI\n    .load(source)?;\nif let Some(error) = view.last_error() {\n    // file:line:column: reason; the last valid tree stays visible\n}\nlet focused = view.response(\"name\").is_some_and(|r| r.has_focus());",
        ),
        EcmlTopic::Loops => (
            "rs",
            "// Rust decides which rows to show and in what order; rows are found by key.\n.list(\n    \"todos\",\n    |s| Box::new(s.todos.iter().filter(move |t| !(s.hide_done && t.done))),\n    |s, id| s.todos.iter_mut().find(|t| t.id == *id),\n    |t| t.id,\n    |row| {\n        row.model(\"done\", |t| t.done, |t, value| t.done = value)\n            .model(\"title\", |t| t.title.clone(), |t, value| t.title = value)\n            .on(\"remove\", |s, id| s.todos.retain(|t| t.id != *id))\n    },\n)",
        ),
        EcmlTopic::NestedLoops => (
            "rs",
            "// A row registers a child list: read gets the parent row, find searches it.\n.list(\"projects\", |s| Box::new(s.projects.iter()),\n      |s, name| s.projects.iter_mut().find(|p| p.name == *name), |p| p.name.clone(),\n      |project| project\n          .bind(\"name\", |_, p| p.name.clone())\n          .list(\"tasks\",\n                |_, p| Box::new(p.tasks.iter()),\n                |p, id| p.tasks.iter_mut().find(|t| t.id == *id),\n                |t| t.id,\n                |task| task\n                    .model(\"done\", |t| t.done, |t, value| t.done = value)\n                    // Handlers receive the key path (project name, task id).\n                    .on(\"remove\", |s, (name, id)| { /* ... */ })))",
        ),
        // The imported file, beside the editable one that draws it.
        EcmlTopic::Components => ("ecml", include_str!("templates/todo_item.ecml")),
        EcmlTopic::Optional => (
            "rs",
            "// An Option binding: None leaves the attribute unset, like none in a template.\n.bind(\"next_todo\", |s| s.todos.iter().find(|t| !t.done).map(|t| t.title.clone()))",
        ),
        EcmlTopic::RustWidgets => ("rs", WIDGETS_SOURCE),
        EcmlTopic::Slot => ("ecml", include_str!("templates/panel.ecml")),
        EcmlTopic::QuickStart
        | EcmlTopic::Text
        | EcmlTopic::Button
        | EcmlTopic::IconButton
        | EcmlTopic::Link
        | EcmlTopic::SegmentedControl
        | EcmlTopic::Select
        | EcmlTopic::Slider
        | EcmlTopic::Field
        | EcmlTopic::Form
        | EcmlTopic::Dialog
        | EcmlTopic::Drawer
        | EcmlTopic::Progress
        | EcmlTopic::Icon
        | EcmlTopic::Avatar
        | EcmlTopic::TextEdit
        | EcmlTopic::Switch
        | EcmlTopic::Checkbox
        | EcmlTopic::Layout
        | EcmlTopic::Frame
        | EcmlTopic::Card
        | EcmlTopic::ScrollArea
        | EcmlTopic::VirtualList
        | EcmlTopic::Separator
        | EcmlTopic::Conditionals
        | EcmlTopic::Styling
        | EcmlTopic::Template => return None,
    })
}

/// A titled part of a topic page below its example and preview, like a Docs section.
pub struct Section {
    pub id: &'static str,
    pub title: &'static str,
    pub body: &'static str,
    pub code: Option<(&'static str, &'static str)>,
    pub demo: Option<Demo>,
}
static QUICK_START: std::sync::LazyLock<[Section; 4]> = std::sync::LazyLock::new(|| {
    [
        Section {
            id: "installation",
            title: "ecml.quickStart.installation:title",
            body: "ecml.quickStart.installation:body",
            code: Some(("toml", crate::versions::VERSIONS.ecml_installation.as_str())),
            demo: None,
        },
        Section {
            id: "template",
            title: "ecml.quickStart.template:title",
            body: "ecml.quickStart.template:body",
            code: Some((
                "ecml",
                "<!-- ui/counter.ecml -->\n<layout item_spacing.y=\"8.0\">\n    <text size=\"heading\">Hello, {{ name }}</text>\n    <text_edit id=\"name\" e-model=\"name\" placeholder=\"Your name\" />\n    <layout main_dir=\"left_to_right\" item_spacing.x=\"8.0\" cross_align=\"center\">\n        <button id=\"increment\" @click=\"increment\">Increment</button>\n        <text>{{ count }}</text>\n    </layout>\n</layout>",
            )),
            demo: None,
        },
        Section {
            id: "view",
            title: "ecml.quickStart.view:title",
            body: "ecml.quickStart.view:body",
            code: Some((
                "rs",
                "use egui_component::ecml;\n\n#[derive(Default)]\nstruct State {\n    name: String,\n    count: i64,\n}\n\nlet view = ecml::View::<State>::builder()\n    .model(\"name\", |s| s.name.clone(), |s, value| s.name = value)\n    .bind(\"count\", |s| s.count)\n    .on(\"increment\", |s| s.count += 1)\n    .load(ecml::source!(\"ui/counter.ecml\"))?;",
            )),
            demo: None,
        },
        Section {
            id: "show",
            title: "ecml.quickStart.show:title",
            body: "ecml.quickStart.show:body",
            code: Some((
                "rs",
                "use egui_component::{ecml, theme::UiTheme};\n\nstruct App {\n    state: State,\n    view: ecml::View<State>,\n    theme: UiTheme,\n}\n\nimpl eframe::App for App {\n    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {\n        egui::CentralPanel::default().show(ui, |ui| {\n            self.view.show(ui, &self.theme.light, &mut self.state);\n        });\n    }\n}\n\nfn main() -> eframe::Result {\n    let app = App {\n        state: State::default(),\n        view, // built as above\n        theme: UiTheme::from_json_bytes(include_bytes!(\"theme.json\")).unwrap(),\n    };\n    eframe::run_native(\"My app\", Default::default(), Box::new(|_| Ok(Box::new(app))))\n}",
            )),
            demo: None,
        },
    ]
});
/// The sections of a topic page, after its example and live preview.
pub fn sections(topic: EcmlTopic) -> &'static [Section] {
    match topic {
        EcmlTopic::QuickStart => &*QUICK_START,
        EcmlTopic::TextEdit => &[Section {
            id: "events",
            title: "ecml.textEdit.events:title",
            body: "ecml.textEdit.events:body",
            code: None,
            demo: Some(Demo::TextEvents),
        }],
        _ => &[],
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demo {
    Counter,
    Text,
    Button,
    IconButton,
    Link,
    SegmentedControl,
    Select,
    Slider,
    Field,
    Form,
    Dialog,
    Drawer,
    Progress,
    Icon,
    Avatar,
    TextEdit,
    Switch,
    Checkbox,
    Layout,
    Frame,
    Card,
    ScrollArea,
    VirtualList,
    Separator,
    Todos,
    Projects,
    Conditionals,
    Styling,
    Optional,
    Components,
    RustWidgets,
    Template,
    Slot,
    TextEvents,
}
impl Demo {
    pub const ALL: [Self; 34] = [
        Self::Counter,
        Self::Todos,
        Self::Projects,
        Self::Conditionals,
        Self::Styling,
        Self::Optional,
        Self::Components,
        Self::RustWidgets,
        Self::Text,
        Self::Button,
        Self::IconButton,
        Self::Link,
        Self::TextEdit,
        Self::TextEvents,
        Self::Switch,
        Self::Checkbox,
        Self::SegmentedControl,
        Self::Select,
        Self::Slider,
        Self::Field,
        Self::Form,
        Self::Dialog,
        Self::Drawer,
        Self::Progress,
        Self::Icon,
        Self::Avatar,
        Self::Layout,
        Self::Frame,
        Self::Card,
        Self::ScrollArea,
        Self::VirtualList,
        Self::Separator,
        Self::Template,
        Self::Slot,
    ];
    /// The live demo on a topic page, if any.
    pub fn for_topic(topic: EcmlTopic) -> Option<Self> {
        Some(match topic {
            EcmlTopic::Bindings => Self::Counter,
            EcmlTopic::Text => Self::Text,
            EcmlTopic::Button => Self::Button,
            EcmlTopic::IconButton => Self::IconButton,
            EcmlTopic::Link => Self::Link,
            EcmlTopic::SegmentedControl => Self::SegmentedControl,
            EcmlTopic::Select => Self::Select,
            EcmlTopic::Slider => Self::Slider,
            EcmlTopic::Field => Self::Field,
            EcmlTopic::Form => Self::Form,
            EcmlTopic::Dialog => Self::Dialog,
            EcmlTopic::Drawer => Self::Drawer,
            EcmlTopic::Progress => Self::Progress,
            EcmlTopic::Icon => Self::Icon,
            EcmlTopic::Avatar => Self::Avatar,
            EcmlTopic::TextEdit => Self::TextEdit,
            EcmlTopic::Switch => Self::Switch,
            EcmlTopic::Checkbox => Self::Checkbox,
            EcmlTopic::Layout => Self::Layout,
            EcmlTopic::Frame => Self::Frame,
            EcmlTopic::Card => Self::Card,
            EcmlTopic::ScrollArea => Self::ScrollArea,
            EcmlTopic::VirtualList => Self::VirtualList,
            EcmlTopic::Separator => Self::Separator,
            EcmlTopic::Loops => Self::Todos,
            EcmlTopic::NestedLoops => Self::Projects,
            EcmlTopic::Conditionals => Self::Conditionals,
            EcmlTopic::Styling => Self::Styling,
            EcmlTopic::Optional => Self::Optional,
            EcmlTopic::Components => Self::Components,
            EcmlTopic::RustWidgets => Self::RustWidgets,
            EcmlTopic::Template => Self::Template,
            EcmlTopic::Slot => Self::Slot,
            EcmlTopic::QuickStart
            | EcmlTopic::Syntax
            | EcmlTopic::Sources
            | EcmlTopic::Diagnostics => {
                return None;
            }
        })
    }
    fn file(self) -> &'static str {
        match self {
            Self::Counter => "counter.ecml",
            Self::Text => "text.ecml",
            Self::Button => "button.ecml",
            Self::IconButton => "icon_button.ecml",
            Self::Link => "link.ecml",
            Self::SegmentedControl => "segmented_control.ecml",
            Self::Select => "select.ecml",
            Self::Slider => "slider.ecml",
            Self::Field => "field.ecml",
            Self::Form => "form.ecml",
            Self::Dialog => "dialog.ecml",
            Self::Drawer => "drawer.ecml",
            Self::Progress => "progress.ecml",
            Self::Icon => "icon.ecml",
            Self::Avatar => "avatar.ecml",
            Self::TextEdit => "text_edit.ecml",
            Self::Switch => "switch.ecml",
            Self::Checkbox => "checkbox.ecml",
            Self::Layout => "layout.ecml",
            Self::Frame => "frame.ecml",
            Self::Card => "card.ecml",
            Self::ScrollArea => "scroll_area.ecml",
            Self::VirtualList => "virtual_list.ecml",
            Self::Separator => "separator.ecml",
            Self::Todos => "todos.ecml",
            Self::Projects => "projects.ecml",
            Self::Conditionals => "conditionals.ecml",
            Self::Styling => "styling.ecml",
            Self::Optional => "optional.ecml",
            Self::Components => "components.ecml",
            Self::RustWidgets => "widgets.ecml",
            Self::Template => "template.ecml",
            Self::Slot => "slot.ecml",
            Self::TextEvents => "text_events.ecml",
        }
    }
    fn template(self) -> &'static str {
        match self {
            Self::Counter => include_str!("templates/counter.ecml"),
            Self::Text => include_str!("templates/text.ecml"),
            Self::Button => include_str!("templates/button.ecml"),
            Self::IconButton => include_str!("templates/icon_button.ecml"),
            Self::Link => include_str!("templates/link.ecml"),
            Self::SegmentedControl => include_str!("templates/segmented_control.ecml"),
            Self::Select => include_str!("templates/select.ecml"),
            Self::Slider => include_str!("templates/slider.ecml"),
            Self::Field => include_str!("templates/field.ecml"),
            Self::Form => include_str!("templates/form.ecml"),
            Self::Dialog => include_str!("templates/dialog.ecml"),
            Self::Drawer => include_str!("templates/drawer.ecml"),
            Self::Progress => include_str!("templates/progress.ecml"),
            Self::Icon => include_str!("templates/icon.ecml"),
            Self::Avatar => include_str!("templates/avatar.ecml"),
            Self::TextEdit => include_str!("templates/text_edit.ecml"),
            Self::Switch => include_str!("templates/switch.ecml"),
            Self::Checkbox => include_str!("templates/checkbox.ecml"),
            Self::Layout => include_str!("templates/layout.ecml"),
            Self::Frame => include_str!("templates/frame.ecml"),
            Self::Card => include_str!("templates/card.ecml"),
            Self::ScrollArea => include_str!("templates/scroll_area.ecml"),
            Self::VirtualList => include_str!("templates/virtual_list.ecml"),
            Self::Separator => include_str!("templates/separator.ecml"),
            Self::Todos => include_str!("templates/todos.ecml"),
            Self::Projects => include_str!("templates/projects.ecml"),
            Self::Conditionals => include_str!("templates/conditionals.ecml"),
            Self::Styling => include_str!("templates/styling.ecml"),
            Self::Optional => include_str!("templates/optional.ecml"),
            Self::Components => include_str!("templates/components.ecml"),
            Self::RustWidgets => include_str!("templates/widgets.ecml"),
            Self::Template => include_str!("templates/template.ecml"),
            Self::Slot => include_str!("templates/slot.ecml"),
            Self::TextEvents => include_str!("templates/text_events.ecml"),
        }
    }
    /// Files the demo imports; only the demo's own file is editable.
    fn imports(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Components => &[("todo_item.ecml", include_str!("templates/todo_item.ecml"))],
            Self::Slot => &[("panel.ecml", include_str!("templates/panel.ecml"))],
            _ => &[],
        }
    }
    fn load(self) -> Result<ecml::View<state::State>, ecml::Error> {
        let mut source = ecml::Source::inline(self.file(), self.template());
        for (name, text) in self.imports() {
            source = source.with_import(*name, *text);
        }
        state::builder()
            // Errors are shown inline below the editor instead of in a floating window.
            .error_window(false)
            .load(source)
    }
}

struct Playground {
    demo: Demo,
    text: String,
    view: ecml::View<state::State>,
}

/// One shared state for every demo: editing the name in one demo updates the others.
pub struct EcmlDocs {
    state: state::State,
    playgrounds: Vec<Playground>,
}
impl EcmlDocs {
    pub fn new() -> Self {
        Self {
            state: state::State {
                enabled: true,
                todos: ["Read the ECML guide", "Try e-for", "Hide done rows"]
                    .into_iter()
                    .zip(1..)
                    .map(|(title, id)| state::Todo {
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
                .map(|((name, tasks), p)| state::Project {
                    name: name.into(),
                    tasks: tasks
                        .iter()
                        .zip(0..)
                        .map(|(title, t)| state::Todo {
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
            },
            playgrounds: Demo::ALL
                .into_iter()
                .map(|demo| Playground {
                    demo,
                    text: demo.template().to_owned(),
                    view: demo.load().expect("gallery ECML demos are valid"),
                })
                .collect(),
        }
    }
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        theme: &Theme,
        locale: Locale,
        demo: Demo,
        surface: card::Style,
    ) {
        let Self { state, playgrounds } = self;
        let playground = playgrounds
            .iter_mut()
            .find(|p| p.demo == demo)
            .expect("every demo has a playground");
        ui.push_id(("ecml-playground", demo.file()), |ui| {
            card::render(
                ui,
                |ui| {
                    ui.set_min_width((ui.available_width() - 2.0).max(0.0));
                    ui.horizontal(|ui| {
                        label(ui, demo.file(), theme);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let edited = playground.text != demo.template();
                            if button::render(
                                ui,
                                locale.text("ecml:reset"),
                                button::Style::new_ghost_sm(theme),
                                button::Options::default().state(if edited {
                                    button::ButtonState::None
                                } else {
                                    button::ButtonState::Disable
                                }),
                            )
                            .clicked()
                            {
                                playground.text = demo.template().to_owned();
                                playground.view.replace(playground.text.clone());
                            }
                        });
                    });
                    ui.add_space(8.0);
                    let wide = ui.available_width() >= 720.0;
                    let editor = |ui: &mut egui::Ui, playground: &mut Playground| {
                        let rows = playground.text.lines().count().clamp(4, 18);
                        let response = text_edit::render_multiline(
                            ui,
                            &mut playground.text,
                            rows,
                            text_edit::Style::new_outline_sm(theme)
                                .text_size(13.0)
                                .max_rows(Some(18)),
                            Default::default(),
                        );
                        if response.changed() {
                            playground.view.replace(playground.text.clone());
                        }
                    };
                    let preview = |ui: &mut egui::Ui,
                                   playground: &mut Playground,
                                   state: &mut state::State| {
                        label(ui, locale.text("ecml:preview"), theme);
                        ui.add_space(8.0);
                        // A wide row scrolls inside its column instead of widening the page.
                        scroll_area::render(
                            ui,
                            "preview",
                            scroll_area::ScrollAxes::Horizontal,
                            |ui| playground.view.show(ui, theme, state),
                            scroll_area::Style::new(theme).auto_shrink([false, true]),
                            Default::default(),
                        );
                        if let Some(error) = playground.view.last_error() {
                            ui.add_space(12.0);
                            text::render(
                                ui,
                                &error.to_string(),
                                text::Style::new(theme)
                                    .size(13.0)
                                    .color(theme.colors.red.l6),
                                Default::default(),
                            );
                            text::render(
                                ui,
                                locale.text("ecml:keptLastValid"),
                                text::Style::new(theme)
                                    .size(13.0)
                                    .color(theme.colors.gray.l6),
                                Default::default(),
                            );
                        }
                    };
                    if wide {
                        ui.columns(2, |columns| {
                            editor(&mut columns[0], playground);
                            preview(&mut columns[1], playground, state);
                        });
                    } else {
                        editor(ui, playground);
                        ui.add_space(16.0);
                        preview(ui, playground, state);
                    }
                    ui.add_space(8.0);
                    text::render(
                        ui,
                        locale.text("ecml:editHint"),
                        text::Style::new(theme)
                            .size(13.0)
                            .color(theme.colors.gray.l6),
                        Default::default(),
                    );
                },
                surface,
            );
        });
    }
}
fn label(ui: &mut egui::Ui, value: &str, theme: &Theme) {
    text::render(
        ui,
        value,
        text::Style::new_heading(theme)
            .size(11.0)
            .color(theme.colors.primary.l6),
        Default::default(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_demo_template_loads_and_has_a_topic() {
        for demo in Demo::ALL {
            demo.load()
                .unwrap_or_else(|e| panic!("{} is invalid: {e}", demo.file()));
        }
        // Every demo appears once, in reading order: a topic's preview, then its sections'.
        let shown: Vec<_> = EcmlTopic::ALL
            .iter()
            .flat_map(|topic| {
                Demo::for_topic(*topic)
                    .into_iter()
                    .chain(sections(*topic).iter().filter_map(|s| s.demo))
            })
            .collect();
        assert_eq!(shown, Demo::ALL);
    }
}
