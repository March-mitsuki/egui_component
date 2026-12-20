//! The gallery starts with egui's fonts and switches to Noto Sans CJK in the background:
//! a native build reads it from this repository, and the Web build (or a native one
//! without the file) downloads it. It becomes the default family, not a fallback, so
//! Latin text gets its weights too: headings and strong text are Bold.
use crate::i18n::Locale;
use eframe::egui;
use egui_component::{
    components::progress::{Progress, ProgressStyle},
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    font::manager::Blob,
    toast::{self, Toast, ToastKind},
};
use std::{
    ops::ControlFlow,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

/// Noto Sans CJK, a variable collection: every weight of every CJK region in one file.
#[cfg(not(target_arch = "wasm32"))]
const FONT_PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../assets/NotoSansCJK-VF.otf.ttc"
);
/// The same file on GitHub, for the Web build.
const FONT_URL: &str = "https://raw.githubusercontent.com/March-mitsuki/egui_component/main/examples/assets/NotoSansCJK-VF.otf.ttc";
/// Moves Noto Sans CJK's glyphs up so text looks centered in its line. Half its line
/// box (ascent 1.160, descent 0.288) minus half its cap height (0.733) is about -0.07,
/// which centers the capitals; -0.1 also takes the lowercase into account and reads as
/// centered.
const NOTO_Y_OFFSET: f32 = -0.1;
const MAX_BYTES: usize = 50 * 1024 * 1024;

/// The collection's faces all cover CJK text, each in one region's glyph shapes.
fn face_for(locale: Locale) -> usize {
    match locale {
        Locale::Ja => 0,              // Japanese
        Locale::Zh | Locale::En => 2, // Simplified Chinese
    }
}

/// The downloaded collection and the face registered from it, kept so that switching the
/// language swaps the face without downloading again.
struct Collection {
    /// The family it registers: the default one, or another in tests.
    family: &'static str,
    data: Option<Blob>,
    registered: Option<usize>,
    wanted: usize,
}
static COLLECTION: Mutex<Collection> = Mutex::new(Collection {
    family: DEFAULT_FONT_FAMILY_ALIAS,
    data: None,
    registered: None,
    wanted: 2,
});

impl Collection {
    fn register(&mut self) -> Result<(), String> {
        let Some(data) = &self.data else {
            return Ok(());
        };
        if self.registered != Some(self.wanted) {
            FONT_MANAGER
                .load_from_bytes(self.family, data.clone(), self.wanted)
                .map_err(|error| error.to_string())?;
            // Its ascent leaves room above the letters for ideographs, so egui, which
            // centers the whole line, draws Latin text about 0.07 em low next to icons.
            FONT_MANAGER.set_y_offset_factor(self.family, NOTO_Y_OFFSET);
            self.registered = Some(self.wanted);
        }
        Ok(())
    }
}

/// Registers the face of the UI's language once the font has downloaded. Cheap; call
/// every frame.
pub fn use_locale(locale: Locale) {
    let mut collection = COLLECTION.lock().unwrap();
    collection.wanted = face_for(locale);
    if let Err(error) = collection.register() {
        // Drop the font rather than retry every frame.
        collection.data = None;
        tracing::warn!("Cannot register the CJK face: {error}");
    }
}

/// Makes `bytes` the default family, in the face of the UI's language.
fn install(bytes: Vec<u8>) -> Result<(), String> {
    let mut collection = COLLECTION.lock().unwrap();
    collection.data = Some(Arc::new(bytes));
    collection.registered = None;
    collection
        .register()
        .inspect_err(|_| collection.data = None)
}

#[derive(Default)]
struct Download {
    bytes: Vec<u8>,
    total: Option<usize>,
    error: Option<String>,
    done: bool,
}

pub fn start(ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    {
        // Reading and parsing 30 MiB takes a moment; keep it off the first frame.
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let loaded = std::fs::read(FONT_PATH)
                .map_err(|error| error.to_string())
                .and_then(install);
            match loaded {
                Ok(()) => {
                    tracing::info!("Loaded the CJK font from {FONT_PATH}");
                    ctx.request_repaint();
                }
                Err(error) => {
                    tracing::info!(
                        "Cannot use the local CJK font {FONT_PATH} ({error}); downloading it"
                    );
                    download(&ctx);
                }
            }
        });
    }
    #[cfg(target_arch = "wasm32")]
    download(ctx);
}

fn download(ctx: &egui::Context) {
    let state = Arc::new(Mutex::new(Download::default()));
    let content_state = state.clone();
    let id = Arc::new(AtomicU64::new(u64::MAX));
    let content_id = id.clone();
    let content = move |ui: &mut egui::Ui| {
        let (received, total, error, done) = {
            let state = content_state.lock().unwrap();
            (
                state.bytes.len(),
                state.total,
                state.error.clone(),
                state.done,
            )
        };
        ui.set_width(260.0_f32.min(ui.available_width()));
        // English remains readable before the multilingual font is installed.
        if done {
            ui.label("Multilingual font ready");
        } else if let Some(error) = error {
            ui.label("Multilingual font download failed");
            ui.label(error);
            if ui.button("Retry").clicked() {
                toast::dismiss(ui.ctx(), content_id.load(Ordering::Relaxed));
                start(ui.ctx());
            }
        } else {
            ui.label("Downloading multilingual font…");
            let value = total
                .filter(|total| *total > 0)
                .map(|total| received as f32 / total as f32);
            let style = ProgressStyle {
                width: 260.0,
                fill: egui::Color32::WHITE,
                track_fill: egui::Color32::from_white_alpha(60),
                ..ProgressStyle::builder().build(ui)
            };
            ui.add(
                Progress::new(value)
                    .style(style)
                    .aria_label("Font download"),
            );
            ui.label(match total {
                Some(total) => format!(
                    "{:.1} / {:.1} MiB",
                    received as f32 / 1048576.0,
                    total as f32 / 1048576.0
                ),
                None => format!("{:.1} MiB downloaded", received as f32 / 1048576.0),
            });
        }
    };
    // Stays until the download ends; the content announces itself.
    let toast_id = Toast::new(ToastKind::Info, "")
        .content(content)
        .duration(None)
        .show(ctx);
    id.store(toast_id, Ordering::Relaxed);
    let ctx = ctx.clone();
    ehttp::streaming::fetch(ehttp::Request::get(FONT_URL), move |part| {
        let mut state = state.lock().unwrap();
        let outcome = match part {
            Err(error) => Err(error),
            Ok(ehttp::streaming::Part::Response(response)) => {
                if !response.ok {
                    Err(format!("HTTP {}", response.status))
                } else {
                    state.total = response
                        .headers
                        .get("content-length")
                        .and_then(|value| value.parse().ok());
                    if state.total.is_some_and(|size| size > MAX_BYTES) {
                        Err("Font exceeds 50 MiB".into())
                    } else {
                        Ok(false)
                    }
                }
            }
            Ok(ehttp::streaming::Part::Chunk(chunk)) => {
                if chunk.is_empty() {
                    install(std::mem::take(&mut state.bytes)).map(|()| true)
                } else if state.bytes.len().saturating_add(chunk.len()) > MAX_BYTES {
                    Err("Font exceeds 50 MiB".into())
                } else {
                    state.bytes.extend_from_slice(&chunk);
                    Ok(false)
                }
            }
        };
        let flow = match outcome {
            Ok(true) => {
                state.bytes = Vec::new();
                state.done = true;
                toast::dismiss(&ctx, toast_id);
                Toast::new(ToastKind::Success, "Multilingual font ready").show(&ctx);
                ControlFlow::Break(())
            }
            Ok(false) => ControlFlow::Continue(()),
            Err(error) => {
                state.bytes = Vec::new();
                state.error = Some(error);
                ControlFlow::Break(())
            }
        };
        ctx.request_repaint();
        flow
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Not the default family, which other tests in this process draw with.
    const FAMILY: &str = "gallery-font-test";

    #[test]
    fn switching_language_swaps_the_face_without_downloading_again() {
        assert_eq!(face_for(Locale::Ja), 0);
        assert_eq!(face_for(Locale::Zh), 2);
        // The test collection has two faces; the gallery's font has five.
        let data: Blob = Arc::new(include_bytes!(
            "../../assets/font-fixtures/GalleryCJK-Test.ttc"
        ));
        let mut collection = Collection {
            family: FAMILY,
            data: Some(data.clone()),
            registered: None,
            wanted: 0,
        };
        let face = || {
            let ctx = egui::Context::default();
            FONT_MANAGER.apply(&ctx);
            ctx.begin_pass(Default::default());
            let family = FONT_MANAGER.get_egui_font_family(
                &ctx,
                FAMILY,
                egui_component::font::weight::FontWeight::Regular,
                false,
            );
            let index = ctx.fonts(|fonts| {
                let definitions = fonts.definitions();
                definitions.font_data[&definitions.families[&family][0]].index
            });
            ctx.end_pass().textures_delta.clear();
            index
        };
        collection.register().unwrap();
        assert_eq!(face(), 0);
        collection.wanted = 1;
        collection.register().unwrap();
        assert_eq!(collection.registered, Some(1));
        assert_eq!(face(), 1);
        FONT_MANAGER.remove_family(FAMILY);
    }
}
