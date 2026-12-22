//! A dashboard built from the egcpkg_grid_layout package: the application keeps the
//! layout as text, and is told when the user changed it.
#[path = "../shared/cjk_font.rs"]
mod cjk_font;
use egcpkg_grid_layout::{Layout, Placement};
use egui_component::{ecml, theme::UiTheme};

struct Panel {
    key: &'static str,
    title: &'static str,
    body: &'static str,
}
struct State {
    panels: Vec<Panel>,
    /// The JSON of a `Layout`.
    layout: String,
    columns: i32,
    saves: i32,
}
impl State {
    /// Where an application would write `layout` to its settings.
    fn save(&mut self) {
        self.saves += 1;
    }
}

fn builder() -> ecml::Builder<State> {
    ecml::View::<State>::builder()
        .package(egcpkg_grid_layout::package())
        .model("layout", |s| s.layout.clone(), |s, v| s.layout = v)
        .bind("columns", |s| s.columns)
        .bind("saves", |s| s.saves)
        .on("save", State::save)
        .list(
            "panels",
            |s| Box::new(s.panels.iter()),
            |s, key| s.panels.iter_mut().find(|p| p.key == *key),
            |p| p.key,
            |panel| {
                panel
                    .bind("key", |_, p| p.key.to_owned())
                    .bind("title", |_, p| p.title.to_owned())
                    .bind("body", |_, p| p.body.to_owned())
            },
        )
}

fn initial_state() -> State {
    let panel = |key, title, body| Panel { key, title, body };
    State {
        panels: vec![
            panel("cpu", "CPU", "12 % of 16 cores"),
            panel("memory", "Memory", "9.4 of 32 GB"),
            panel("log", "Log", "Nothing to report"),
        ],
        layout: Layout::new()
            .with("cpu", Placement::new(0, 0, 6, 4))
            .with("memory", Placement::new(6, 0, 6, 4))
            .with("log", Placement::new(0, 4, 12, 3))
            .to_json(),
        columns: 12,
        saves: 0,
    }
}

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap()
}

struct App {
    state: State,
    view: ecml::View<State>,
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The panel takes the theme's background so the two never disagree.
        let page = egui_component::theme::current(ui).colors.bg.subtle;
        ui.ctx()
            .global_style_mut(|style| style.visuals.panel_fill = page);
        egui::CentralPanel::default().show(ui, |ui| {
            self.view.show(ui, &mut self.state);
        });
    }
}

fn main() -> eframe::Result {
    let view = builder()
        .load(ecml::source!("examples/dashboard/dashboard.ecml"))
        .expect("initial ECML template must be valid");
    let app = App {
        state: initial_state(),
        view,
    };
    eframe::run_native(
        "egcpkg_grid_layout dashboard — edit examples/dashboard/dashboard.ecml or ecml/*.ecml",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([760.0, 460.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            cjk_font::install(&cc.egui_ctx);
            egui_extras::install_image_loaders(&cc.egui_ctx);
            egui_component::set_theme(&cc.egui_ctx, theme());
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, RawInput, Rect, vec2};

    /// Runs a frame and returns where each text was drawn.
    fn frame(
        ctx: &egui::Context,
        view: &mut ecml::View<State>,
        state: &mut State,
        events: Vec<Event>,
    ) -> Vec<(String, Rect)> {
        let input = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(760.0, 460.0))),
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| view.show(ui, state));
        fn collect(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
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
        assert!(view.last_error().is_none(), "{:?}", view.last_error());
        texts
    }
    fn at(texts: &[(String, Rect)], text: &str) -> Pos2 {
        let found = texts.iter().find(|(t, _)| t == text);
        found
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
    fn a_panel_dragged_by_its_title_changes_the_layout_once() {
        let ctx = egui::Context::default();
        egui_component::set_theme(&ctx, theme());
        cjk_font::install(&ctx);
        let mut view = builder()
            .load(ecml::source!("examples/dashboard/dashboard.ecml"))
            .unwrap();
        let mut state = initial_state();
        let before = state.layout.clone();
        frame(&ctx, &mut view, &mut state, vec![]);
        let texts = frame(&ctx, &mut view, &mut state, vec![]);
        let mut drag = |state: &mut State, from: Pos2, to: Pos2| {
            let press = vec![Event::PointerMoved(from), button(from, true)];
            frame(&ctx, &mut view, state, press);
            for step in 1..=10 {
                let pos = from + (to - from) * (step as f32 / 10.0);
                frame(&ctx, &mut view, state, vec![Event::PointerMoved(pos)]);
            }
            frame(&ctx, &mut view, state, vec![button(to, false)]);
            frame(&ctx, &mut view, state, vec![]);
        };
        let across = at(&texts, "Memory") - at(&texts, "CPU");
        // The text under the title is no handle.
        let body = at(&texts, "12 % of 16 cores");
        drag(&mut state, body, body + across);
        assert_eq!((state.saves, &state.layout), (0, &before));

        let title = at(&texts, "CPU");
        drag(&mut state, title, title + across);
        assert_eq!(state.saves, 1);
        let layout = Layout::from_json(&state.layout).unwrap();
        assert_eq!(layout.get("cpu"), Some(Placement::new(6, 0, 6, 4)));
        assert_eq!(layout.get("memory"), Some(Placement::new(6, 4, 6, 4)));
    }
}
