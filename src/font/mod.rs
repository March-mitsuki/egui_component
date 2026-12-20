//! Fonts: families, weights and the manager that loads them into egui.
//!
//! [`FONT_MANAGER`] holds the font data for the whole process. Load or replace a
//! family on it, then [`FontManager::apply`] it to a `Context`; components find a
//! weight with [`FontManager::get_egui_font_family`].
use std::sync::LazyLock;

mod manager;
mod weight;

pub use manager::{Blob, FamilyKey, FontFace, FontManager};
pub use weight::FontWeight;

/// The family components draw with by default.
pub const DEFAULT_FONT_FAMILY_ALIAS: &str = "NotoSans";

/// The font manager components read; load your fonts on it.
pub static FONT_MANAGER: LazyLock<FontManager> = LazyLock::new(FontManager::new);
