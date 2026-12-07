//! Noto Sans CJK from the repository's `examples/assets`, the default font of these
//! examples and of their tests: they run in this repository, so they read the file
//! instead of downloading it as the Web gallery does, and the tests lay out text as
//! the running app does.
use egui_component::{
    consts::{DEFAULT_FONT_FAMILY_ALIAS, FONT_MANAGER},
    font::manager::FontManager,
};
use std::sync::Once;

/// A variable collection: one file draws every weight of Latin, Chinese, Japanese and
/// Korean text. Face 2 has Simplified Chinese glyph shapes.
const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../examples/assets/NotoSansCJK-VF.otf.ttc"
);

/// Gives `ctx` the font, read once per process; egui's own fonts stay if the file
/// cannot be read. Cheap: call before every frame.
pub fn apply(ctx: &egui::Context) {
    static LOAD: Once = Once::new();
    LOAD.call_once(|| {
        let loaded = FontManager::read_file(PATH)
            .and_then(|data| FONT_MANAGER.load_from_bytes(DEFAULT_FONT_FAMILY_ALIAS, data, 2));
        if let Err(error) = loaded {
            eprintln!("Using egui's default fonts: {error}");
        }
    });
    FONT_MANAGER.apply(ctx);
}
