use eframe::egui;
use egui_component::components::button::{Button, ButtonStyle};
use egui_component::theme::{ButtonSize, ButtonVariant, UiTheme};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "egui_component demo",
        options,
        Box::new(|cc| {
            // Load the theme from theme.json; components draw its light or dark half,
            // as egui's visuals are.
            let ui_theme = UiTheme::from_json_bytes(include_bytes!("theme.json"))
                .expect("Failed to load theme.json");
            egui_component::set_theme(&cc.egui_ctx, ui_theme);
            cc.egui_ctx.set_theme(egui::Theme::Dark);
            Ok(Box::new(MyApp {
                test_text: String::new(),
            }))
        }),
    )
}

struct MyApp {
    test_text: String,
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if ui.ctx().input(|i| i.viewport().close_requested()) {
            // prevent macOS touch bar crash report
            std::process::exit(0);
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.text_edit_singleline(&mut self.test_text);
                ui.heading("Hello egui_component!");
                ui.add_space(20.0);

                let button_width = 128.0;

                // egui_component button: solid and medium unless styled.
                if ui
                    .add(Button::new("Toggle Theme").width(button_width))
                    .clicked()
                {
                    let dark = ui.visuals().dark_mode;
                    ui.ctx().set_theme(if dark {
                        egui::Theme::Light
                    } else {
                        egui::Theme::Dark
                    });
                }

                ui.add_space(24.0);

                // change egui spacing only inside this scope
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = 12.0;

                    // Native egui button
                    if ui.button("Native egui button").clicked() {
                        println!("Button clicked!");
                    }

                    // egui_component buttons, one per variant
                    for (text, variant) in [
                        ("Solid", ButtonVariant::Solid),
                        ("Surface", ButtonVariant::Surface),
                        ("Outline", ButtonVariant::Outline),
                        ("Ghost", ButtonVariant::Ghost),
                    ] {
                        let style = ButtonStyle::from_theme(ui, variant, None, ButtonSize::Md);
                        ui.add(Button::new(text).style(style).width(button_width));
                    }
                });
            });
        });
    }
}
