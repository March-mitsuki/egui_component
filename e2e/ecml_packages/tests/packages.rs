//! An application mixing its own templates and widgets with two packages from other
//! crates, one of which depends on the other. Run it in debug, where packages read their
//! folders, and with `--release`, where `ecml::package!` embeds them.
use egui::{Event, PointerButton, Pos2, RawInput};
use egui_component::ecml::{self, Source, View};
use egui_component::theme::{Theme, UiTheme};

#[derive(Default)]
struct State {
    items: Vec<String>,
    dropped: String,
    discarded: Vec<String>,
    name: String,
    note: String,
    saved: usize,
}
fn builder() -> ecml::Builder<State> {
    View::<State>::builder()
        .package(egcpkg_dnd::package())
        .package(ecml_packages_e2e::package())
        .model("dropped", |s| s.dropped.clone(), |s, v| s.dropped = v)
        .on("discard", |s| {
            let dropped = std::mem::take(&mut s.dropped);
            s.items.retain(|item| *item != dropped);
            s.discarded.push(dropped);
        })
        .widget("drop_zone", |w| w.show(|ui, _| ui.label("app drop_zone")))
        .list(
            "items",
            |s| Box::new(s.items.iter()),
            |s, name| s.items.iter_mut().find(|item| *item == name),
            |item| item.clone(),
            |item| {
                item.bind("name", |_, i| i.clone())
                    .bind("payload", |_, i| i.clone())
            },
        )
}
fn theme() -> Theme {
    UiTheme::from_json_bytes(include_bytes!("../../../examples/theme.json"))
        .unwrap()
        .light
}
fn frame(
    ctx: &egui::Context,
    view: &mut View<State>,
    state: &mut State,
    events: Vec<Event>,
) -> Vec<(String, egui::Rect)> {
    let theme = theme();
    let output = ctx.run_ui(
        RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(400.0, 400.0),
            )),
            ..Default::default()
        },
        |ui| view.show(ui, &theme, state),
    );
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
    let mut texts = vec![];
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut texts);
    }
    output.drop_without_applying_deltas();
    texts
}
fn at(texts: &[(String, egui::Rect)], text: &str) -> Pos2 {
    texts
        .iter()
        .find(|(t, _)| t == text)
        .unwrap_or_else(|| panic!("'{text}' is drawn"))
        .1
        .center()
}
fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

#[test]
fn an_app_mixes_its_files_with_packages_from_other_crates() {
    let ctx = egui::Context::default();
    let mut view = builder().load(ecml::source!("tests/ui/app.ecml")).unwrap();
    let mut state = State {
        items: vec!["apple".into(), "pear".into()],
        ..Default::default()
    };
    let texts = frame(&ctx, &mut view, &mut state, vec![]);
    assert!(view.last_error().is_none(), "{:?}", view.last_error());
    // One widget name, three namespaces: each file drew its own.
    at(&texts, "app drop_zone");
    at(&texts, "e2e Trash");

    let from = at(&texts, "pear");
    let to = at(&texts, "e2e Trash");
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::PointerMoved(from), button(from, true)],
    );
    for step in 1..=10 {
        let pos = from + (to - from) * (step as f32 / 10.0);
        frame(&ctx, &mut view, &mut state, vec![Event::PointerMoved(pos)]);
    }
    frame(&ctx, &mut view, &mut state, vec![button(to, false)]);
    let texts = frame(&ctx, &mut view, &mut state, vec![]);
    assert_eq!(state.discarded, ["pear"], "the drop ran the app's handler");
    assert_eq!(state.items, ["apple"]);
    assert!(texts.iter().all(|(t, _)| t != "pear"));
}

#[test]
fn a_dependency_is_importable_only_when_the_app_registers_it() {
    let error = View::<State>::builder()
        .package(ecml_packages_e2e::package())
        .model("dropped", |s| s.dropped.clone(), |s, v| s.dropped = v)
        .on("discard", |_| {})
        .load(Source::inline(
            "app.ecml",
            "import Draggable from \"egcpkg_dnd/draggable.ecml\"\n<Draggable payload=\"x\"><text>x</text></Draggable>",
        ))
        .err()
        .expect("egcpkg_dnd is only the e2e package's dependency");
    assert!(
        error
            .message
            .contains("package 'egcpkg_dnd' is not registered"),
        "{error}"
    );
    // Registered alongside the package that depends on it, it is the same package.
    View::<State>::builder()
        .package(ecml_packages_e2e::package())
        .package(egcpkg_dnd::package())
        .load(Source::inline(
            "app.ecml",
            "import Draggable from \"egcpkg_dnd/draggable.ecml\"\n<Draggable payload=\"x\"><text>x</text></Draggable>",
        ))
        .unwrap();
}

#[test]
fn a_package_input_is_checked_by_the_apps_validator() {
    let ctx = egui::Context::default();
    let mut view = View::<State>::builder()
        .package(ecml_packages_e2e::package())
        .model("name", |s| s.name.clone(), |s, v| s.name = v)
        .model("note", |s| s.note.clone(), |s, v| s.note = v)
        .validator("required", |s| {
            if s.name.is_empty() {
                Err("Name is required".into())
            } else {
                Ok(())
            }
        })
        .on("save", |s| s.saved += 1)
        .load(Source::inline(
            "app.ecml",
            r#"import TextField from "ecml_packages_e2e/text_field.ecml"
<layout>
    <form @submit="save">
        <TextField label="Name" :value="name" :rule="required" placeholder="Your name" />
        <button @click="$submit">Save</button>
    </form>
    <TextField label="Note" :value="note" />
</layout>"#,
        ))
        .unwrap();
    let mut state = State::default();
    let texts = frame(&ctx, &mut view, &mut state, vec![]);
    assert!(view.last_error().is_none(), "{:?}", view.last_error());
    at(&texts, "Your name");
    let save = at(&texts, "Save");
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::PointerMoved(save), button(save, true)],
    );
    frame(&ctx, &mut view, &mut state, vec![button(save, false)]);
    let texts = frame(&ctx, &mut view, &mut state, vec![]);
    assert_eq!(state.saved, 0);
    at(&texts, "Name is required");

    state.name = "Ann".into();
    let save = at(&texts, "Save");
    frame(
        &ctx,
        &mut view,
        &mut state,
        vec![Event::PointerMoved(save), button(save, true)],
    );
    frame(&ctx, &mut view, &mut state, vec![button(save, false)]);
    frame(&ctx, &mut view, &mut state, vec![]);
    assert_eq!(state.saved, 1);
}
