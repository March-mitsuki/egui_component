use eframe::egui;
use egui_component::components::{button::Button, window::Window};
use egui_component::theme::UiTheme;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([600.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Custom Window Component Demo",
        options,
        Box::new(move |cc| {
            // Load the theme from theme.json; components draw its light half.
            let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json"))
                .expect("Failed to load theme.json");
            egui_component::set_theme(&cc.egui_ctx, ui_theme);
            cc.egui_ctx.set_theme(egui::Theme::Light);
            // Set up custom fonts from our font manager
            egui_component::consts::FONT_MANAGER.apply(&cc.egui_ctx);
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::new(MyApp { is_open: true }))
        }),
    )
}

struct MyApp {
    is_open: bool,
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.ctx().input(|i| i.viewport().close_requested()) {
            // prevent macOS touch bar crash report
            std::process::exit(0);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Custom Window Component Example");
            ui.add_space(8.0);

            egui::Window::new("Native Window").show(ui.ctx(), |ui| ui.button("hello"));

            // Re-open window button if closed
            if !self.is_open {
                // Using our own button component!
                if ui.add(Button::new("Re-open Window")).clicked() {
                    self.is_open = true;
                }
            } else {
                ui.label("Use the custom header bar to drag, collapse, or close the window.");
            }

            // Drawn like egui::Window: the title bar drags it, the close button sets
            // `is_open` to false.
            Window::new("Drag Here to Move Window")
                .id(egui::Id::unique("custom_drag_window"))
                .open(&mut self.is_open)
                .default_pos([150.0, 150.0])
                .show(ui.ctx(), |ui| {
                    ui.vertical(|ui| {
                        ui.add_space(8.0);
                        ui.label("This is the window body content.");
                        ui.label("Try dragging this text area: it will not drag the window.");
                        ui.add_space(12.0);

                        // Using our own button component!
                        ui.add(Button::new("Click Me"));
                    });
                });
        });
    }
}
