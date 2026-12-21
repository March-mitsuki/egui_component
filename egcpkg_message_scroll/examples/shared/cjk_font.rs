//! Noto Sans CJK from the repository's `examples/assets`, the default font of these
//! examples and of their tests: they run in this repository, so they read the file
//! instead of downloading it as the Web gallery does, and the tests lay out text as
//! the running app does.
use egui_component::font::{self, Blob, FontFace};
use std::sync::OnceLock;

/// A variable collection: one file draws every weight of Latin, Chinese, Japanese and
/// Korean text. Face 2 has Simplified Chinese glyph shapes.
const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../examples/assets/NotoSansCJK-VF.otf.ttc"
);

/// Gives `ctx` the font, read once per process; egui's own fonts stay if the file
/// cannot be read. Call it once when the app starts: the font stays in `ctx`, and
/// components draw with it from the next pass.
pub fn install(ctx: &egui::Context) {
    static FILE: OnceLock<Option<Blob>> = OnceLock::new();
    let file = FILE.get_or_init(|| match FontFace::from_path(PATH) {
        Ok(face) => Some(face.data()),
        Err(error) => {
            eprintln!("Using egui's default fonts: {error}");
            None
        }
    });
    if let Some(data) = file
        && let Err(error) = font::add(ctx, "Noto Sans CJK", FontFace::new(data.clone()).index(2))
    {
        eprintln!("Using egui's default fonts: {error}");
    }
}
