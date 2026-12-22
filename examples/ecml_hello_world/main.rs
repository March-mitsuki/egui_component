use egui_component::{ecml, theme::UiTheme};

/// The template sees only the marked fields and methods.
#[derive(Default, ecml::Bind)]
struct State {
    #[model]
    name: String,
    #[bind]
    count: i32,
    #[model]
    enabled: bool,
    dark: bool,
    /// Space above the card, computed by the host each frame to center it vertically.
    #[bind]
    top_space: f32,
}
#[ecml::bind]
impl State {
    #[bind]
    fn can_increment(&self) -> bool {
        self.enabled && self.count < 10
    }
    #[bind]
    fn theme_label(&self) -> String {
        if self.dark { "Light mode" } else { "Dark mode" }.to_owned()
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
    fn toggle_theme(&mut self) {
        self.dark = !self.dark;
    }
}
struct App {
    state: State,
    view: ecml::View<State>,
}
impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // The template toggles `dark` in the state; the host sets egui's visuals from it,
        // and the components draw the theme's dark or light half to match. The pass is
        // drawn again so this frame already shows the new mode.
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
            // egui cannot center a group it has not measured, so center it from Rust:
            // read the card's height from the previous show, and bind the space above it.
            let available = ui.available_height();
            let card = self.view.response("page").map_or(0.0, |r| r.rect.height());
            // The spacer and the card are two items, so item_spacing.y separates them.
            let gap = ui.spacing().item_spacing.y;
            let top_space = ((available - card) / 2.0 - gap).max(0.0);
            if top_space != self.state.top_space {
                self.state.top_space = top_space;
                // On the first frame, or after the card or window changes size, redraw
                // this pass with the new space so the card never shows off-center.
                ui.ctx().request_discard("center the ECML card");
            }
            self.view.show(ui, &mut self.state);
        });
    }
}
fn main() -> eframe::Result {
    let view = ecml::View::<State>::builder()
        .derived()
        .load(ecml::source!("examples/ecml_hello_world/counter.ecml"))
        .expect("initial ECML template must be valid");
    let app = App {
        state: State {
            enabled: true,
            dark: true,
            ..Default::default()
        },
        view,
    };
    eframe::run_native(
        "ECML prototype — edit examples/ecml_hello_world/counter.ecml",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default().with_inner_size([480.0, 460.0]),
            ..Default::default()
        },
        Box::new(move |cc| {
            let theme = UiTheme::from_json_bytes(include_bytes!("../theme.json")).unwrap();
            egui_component::set_theme(&cc.egui_ctx, theme);
            Ok(Box::new(app))
        }),
    )
}
