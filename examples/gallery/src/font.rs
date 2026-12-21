//! The gallery starts with egui's fonts and switches to Noto Sans CJK in the background:
//! a native build reads it from this repository, and the Web build (or a native one
//! without the file) downloads it. It becomes the default family, not a fallback, so
//! Latin text gets its weights too: headings and strong text are Bold.
use crate::i18n::Locale;
use eframe::egui;
use egui_component::{
    components::progress::{Progress, ProgressStyle},
    font::{self, Blob, FontFace},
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
fn face_for(locale: Locale) -> u32 {
    match locale {
        Locale::Ja => 0,              // Japanese
        Locale::Zh | Locale::En => 2, // Simplified Chinese
    }
}

/// The family the gallery draws with: the components' default font.
pub const FAMILY: &str = "Noto Sans CJK";

/// The downloaded collection, kept so that switching the language swaps the face
/// without downloading again.
static DATA: Mutex<Option<Blob>> = Mutex::new(None);

/// The face of `data` for `locale`, shifted as Noto Sans CJK needs.
fn face(data: &Blob, locale: Locale) -> FontFace {
    FontFace::new(data.clone())
        .index(face_for(locale))
        // Its ascent leaves room above the letters for ideographs, so egui, which
        // centers the whole line, draws Latin text about 0.07 em low next to icons.
        .y_offset(NOTO_Y_OFFSET)
}

/// Gives `ctx` the face of the UI's language once the font has downloaded. Cheap; call
/// every frame: the same face again changes nothing.
pub fn use_locale(ctx: &egui::Context, locale: Locale) {
    let mut data = DATA.lock().unwrap();
    if let Some(bytes) = &*data
        && let Err(error) = font::set_family(ctx, FAMILY, [face(bytes, locale)])
    {
        // Drop the font rather than retry every frame.
        *data = None;
        tracing::warn!("Cannot use the CJK font: {error}");
    }
}

/// Keeps `bytes` for [`use_locale`] if they are a font collection.
fn install(bytes: Vec<u8>) -> Result<(), String> {
    ttf_parser::Face::parse(&bytes, 0).map_err(|error| error.to_string())?;
    *DATA.lock().unwrap() = Some(Arc::new(bytes));
    Ok(())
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
    use egui_component::font::FontWeight;

    #[test]
    fn switching_language_swaps_the_face_without_downloading_again() {
        assert_eq!(face_for(Locale::Ja), 0);
        assert_eq!(face_for(Locale::Zh), 2);
        // The test collection has two faces; the gallery's font has five.
        let data: Blob = Arc::new(include_bytes!(
            "../../assets/font-fixtures/GalleryCJK-Test.ttc"
        ));
        let ctx = egui::Context::default();
        let index = |face: FontFace| {
            font::set_family(&ctx, FAMILY, [face]).unwrap();
            let mut index = None;
            for _ in 0..2 {
                ctx.run_ui(Default::default(), |ui| {
                    let family = font::egui_family(ui.ctx(), None, FontWeight::Regular, false);
                    index = ui.ctx().fonts(|fonts| {
                        let definitions = fonts.definitions();
                        let first = definitions.families.get(&family)?.first()?;
                        Some(definitions.font_data[first].index)
                    });
                })
                .textures_delta
                .clear();
            }
            index
        };
        assert_eq!(index(face(&data, Locale::Ja)), Some(0));
        assert_eq!(index(face(&data, Locale::Ja).index(1)), Some(1));
    }
}
