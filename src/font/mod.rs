//! Fonts for a `Context`: families with weights, the default font of components, and
//! egui's own fonts if you want them to match.
//!
//! egui's font table is the one catalog. Put fonts into it with [`add`], or with egui's
//! own `ctx.set_fonts` / `ctx.add_font`; [`set_default`] and [`set_egui_family`] pick
//! from both by name. Each call takes effect at the start of the next pass, with nothing
//! to call every frame.
//!
//! ```no_run
//! # fn f(ctx: &egui::Context, inter: Vec<u8>, cjk: Vec<u8>) -> anyhow::Result<()> {
//! use egui_component::font::{self, FontFace};
//!
//! font::add(ctx, "Inter", FontFace::new(inter))?; // every weight of a variable font
//! font::add(ctx, "Noto Sans SC", FontFace::new(cjk).index(2).y_offset(-0.07))?;
//! // Components draw with Inter, and with Noto Sans SC where Inter lacks a character.
//! font::set_default(ctx, ["Inter", "Noto Sans SC"]);
//! // Optional: egui's own widgets too, in the regular weight.
//! font::set_egui_family(ctx, egui::FontFamily::Proportional, ["Inter", "Noto Sans SC"]);
//! # Ok(()) }
//! ```
//!
//! Without [`set_default`], components use every family added with [`add`], in the
//! order added; with none, egui's own fonts. egui's `Proportional` and `Monospace`
//! families stay as they are unless [`set_egui_family`] changes them.
//!
//! If the app later replaces egui's table with `ctx.set_fonts`, its table wins: faces
//! added here that it leaves out are gone, and so are changes from [`set_egui_family`].
//! The default font still applies to components, picked from the new table. Call
//! `ctx.set_fonts` when the fonts change, not every frame, or the two keep replacing
//! each other's work.

mod catalog;
mod face;
mod weight;

use std::borrow::Cow;

use catalog::{Catalog, Name};
pub use face::{Blob, FontBytes, FontFace};
pub use weight::FontWeight;

/// What a component's text draws in: a font, a size and a weight, as egui's `FontId`
/// with a weight. Every component with text has one in its style, as `font`.
#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    /// A font name, as [`set_default`] takes; `None` for the default fonts. A name not
    /// loaded draws with the default fonts.
    pub family: Option<Cow<'static, str>>,
    pub size: f32,
    pub weight: FontWeight,
}

impl Font {
    /// The default fonts at `size` and `weight`.
    pub fn new(size: f32, weight: FontWeight) -> Self {
        Self {
            family: None,
            size,
            weight,
        }
    }

    /// The egui font to lay text out with, from `ctx`'s fonts. Call during a pass.
    pub fn font_id(&self, ctx: &egui::Context) -> egui::FontId {
        egui::FontId::new(
            self.size,
            egui_family(ctx, self.family.as_deref(), self.weight, false),
        )
    }
}

fn catalog(ctx: &egui::Context) -> egui::plugin::TypedPluginHandle<Catalog> {
    ctx.plugin_or_default::<Catalog>()
}

fn names<S: AsRef<str>>(names: impl IntoIterator<Item = S>) -> Vec<Name> {
    names.into_iter().map(|n| Name::new(n.as_ref())).collect()
}

/// Adds `face` to the font `family` of `ctx`, replacing the family's face of the same
/// weight and style. Names match trimmed and in any case. Adding the same face again
/// does nothing, so this is cheap to call every frame.
///
/// The face goes into egui's font table at the start of the next pass, kept beside the
/// app's own fonts; it fails, changing nothing, if the data is not a font.
pub fn add(ctx: &egui::Context, family: &str, face: FontFace) -> anyhow::Result<()> {
    let handle = catalog(ctx);
    let mut catalog = handle.lock();
    if catalog.add(family, face)? {
        catalog.changed(ctx);
    }
    Ok(())
}

/// Replaces every face of `family` at once, as when switching a language's glyphs.
/// Nothing changes if any face fails to read or two share a weight and style.
pub fn set_family(
    ctx: &egui::Context,
    family: &str,
    faces: impl IntoIterator<Item = FontFace>,
) -> anyhow::Result<()> {
    let handle = catalog(ctx);
    let mut catalog = handle.lock();
    if catalog.set_family(family, faces.into_iter().collect())? {
        catalog.changed(ctx);
    }
    Ok(())
}

/// Removes a family added with [`add`] or [`set_family`] from egui's font table.
/// Returns whether there was one.
pub fn remove(ctx: &egui::Context, family: &str) -> bool {
    let Some(handle) = ctx.plugin_opt::<Catalog>() else {
        return false;
    };
    let mut catalog = handle.lock();
    let removed = catalog.remove(family);
    if removed {
        catalog.changed(ctx);
    }
    removed
}

/// The fonts components draw with, first to last: each draws the characters the ones
/// before it lack. A name is a family added with [`add`], or the key of a font the app
/// put in egui's table itself, such as egui's own `"Hack"`; names not loaded are
/// skipped until they are.
pub fn set_default<S: AsRef<str>>(ctx: &egui::Context, families: impl IntoIterator<Item = S>) {
    let handle = catalog(ctx);
    let mut catalog = handle.lock();
    if catalog.set_default(names(families)) {
        catalog.changed(ctx);
    }
}

/// Puts the regular face of each of `fonts` first in egui's own `family`, usually
/// `Proportional` or `Monospace`, so egui's widgets draw with them; egui's fonts stay
/// after them for the characters they lack. Names are as in [`set_default`]. A later
/// call for the same family replaces the fonts an earlier one put there.
///
/// egui's families have no weights, so bold needs a component of ours.
pub fn set_egui_family<S: AsRef<str>>(
    ctx: &egui::Context,
    family: egui::FontFamily,
    fonts: impl IntoIterator<Item = S>,
) {
    let handle = catalog(ctx);
    let mut catalog = handle.lock();
    catalog.set_egui_family(family, names(fonts));
    catalog.changed(ctx);
}

/// The egui family that draws `family` in `weight` and `italic`, falling back to the
/// default fonts for missing characters; `None`, or a name not loaded, gives the
/// default fonts alone. For text you lay out yourself:
///
/// ```no_run
/// # fn f(ui: &egui::Ui, pos: egui::Pos2) {
/// use egui_component::font::{self, FontWeight};
/// let family = font::egui_family(ui.ctx(), Some("Inter"), FontWeight::Bold, false);
/// let font = egui::FontId::new(16.0, family);
/// ui.painter().text(pos, egui::Align2::LEFT_TOP, "Hi", font, egui::Color32::WHITE);
/// # }
/// ```
///
/// Call during a pass. Until fonts are added, and in the pass a new name is first
/// asked for, this is egui's `Proportional`, or the default fonts.
pub fn egui_family(
    ctx: &egui::Context,
    family: Option<&str>,
    weight: FontWeight,
    italic: bool,
) -> egui::FontFamily {
    let Some(handle) = ctx.plugin_opt::<Catalog>() else {
        return egui::FontFamily::Proportional;
    };
    let name = family.map(Name::new).filter(|n| !n.is_empty());
    if let Some(name) = &name {
        if let Some(found) = catalog::built(ctx, Some(name), weight, italic) {
            return found;
        }
        let mut catalog = handle.lock();
        if catalog.request(name.clone()) {
            catalog.changed(ctx);
        }
    }
    catalog::built(ctx, None, weight, italic).unwrap_or(egui::FontFamily::Proportional)
}

/// egui's `Monospace` followed by the default fonts, for code of ours, such as a
/// Markdown code block, that should draw Chinese in a comment without changing egui's
/// own `Monospace`.
#[cfg_attr(not(any(feature = "markdown", feature = "code")), allow(dead_code))]
pub(crate) fn code_family(ctx: &egui::Context) -> egui::FontFamily {
    if ctx.plugin_opt::<Catalog>().is_none() {
        return egui::FontFamily::Monospace;
    }
    catalog::code(ctx).unwrap_or(egui::FontFamily::Monospace)
}

/// Every font name [`set_default`] can use: families added here, then the keys of fonts
/// the app put in egui's table. Call during a pass.
pub fn families(ctx: &egui::Context) -> Vec<String> {
    let table = ctx.fonts(|f| f.definitions().clone());
    match ctx.plugin_opt::<Catalog>() {
        Some(handle) => handle.lock().names(&table),
        None => table.font_data.keys().cloned().collect(),
    }
}

#[cfg(test)]
#[path = "font_tests.rs"]
mod tests;
