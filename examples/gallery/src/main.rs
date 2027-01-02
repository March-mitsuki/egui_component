//! The egui_component gallery, rewritten: pages are Markdown files with ECML under
//! `content/`, drawn by `ecml::View`s, and Rust draws the shell around them (header,
//! sidebar, outline), the home page and the live demos.
// With `profiling` a release build keeps its console, to print the report there.
#![cfg_attr(
    all(not(debug_assertions), not(feature = "profiling")),
    windows_subsystem = "windows"
)]

use egui_component::theme::UiTheme;

#[cfg(not(target_arch = "wasm32"))]
mod logging;

mod api_examples;
mod app;
mod catalog;
mod code_font;
mod demo_source;
mod demos;
mod ecml_demos;
mod font;
mod home;
mod i18n;
mod package_demos;
mod pages;
#[cfg(feature = "profiling")]
mod performance;
mod player;
mod reference;
mod routes;
mod shell;
mod theme_generator;
mod versions;

use app::GalleryApp;

fn theme() -> UiTheme {
    UiTheme::from_json_bytes(include_bytes!("../../theme.json")).expect("valid theme.json")
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let _logger_guard = logging::init_logging();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_title("egui_component")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!(
                    "../assets/icons/egui_component-icon-256-light.png"
                ))
                .expect("valid gallery logo"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "egui_component Gallery",
        options,
        Box::new(|cc| {
            // Components draw with Noto Sans CJK once it arrives; the code font is not
            // one of their fonts.
            egui_component::font::set_default(&cc.egui_ctx, [font::FAMILY]);
            egui_extras::install_image_loaders(&cc.egui_ctx);
            let app = GalleryApp::new(theme(), &cc.egui_ctx)?;
            font::start(&cc.egui_ctx);
            code_font::start(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();
    console_error_panic_hook::set_once();
    #[cfg(feature = "profiling")]
    performance::init();
    let canvas = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("the_canvas_id"))
        .expect("Gallery canvas is missing")
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .expect("Gallery element must be a canvas");
    wasm_bindgen_futures::spawn_local(async {
        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    // Components draw with Noto Sans CJK once it arrives; the code font is not
                    // one of their fonts.
                    egui_component::font::set_default(&cc.egui_ctx, [font::FAMILY]);
                    egui_extras::install_image_loaders(&cc.egui_ctx);
                    let app = GalleryApp::new(theme(), &cc.egui_ctx)?;
                    font::start(&cc.egui_ctx);
                    code_font::start(&cc.egui_ctx);
                    Ok(Box::new(app))
                }),
            )
            .await;
        if let Some(loading_text) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("loading_text"))
        {
            match start_result {
                Ok(_) => loading_text.remove(),
                Err(e) => loading_text.set_text_content(Some(&format!(
                    "The app has crashed. See the developer console for details. {e:?}"
                ))),
            }
        }
    });
}
