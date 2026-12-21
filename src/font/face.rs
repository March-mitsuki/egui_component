//! A font file to add with [`super::add`], and what reading it finds.

use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::{fs::File, io::Read, path::Path};

use super::FontWeight;

/// Shared, immutable font file bytes: egui's [`egui::epaint::text::Blob`]. Cloning one
/// does not copy the file, so a collection (`.ttc`/`.otc`) read once can give each of
/// its faces, and every weight of a variable face, without holding the file twice.
pub use egui::epaint::text::Blob;

const MAX_FONT_FILE_SIZE: usize = 50 * 1024 * 1024;

/// Font file bytes that [`FontFace::new`] takes without copying: a `Vec<u8>`, a
/// `&'static [u8]` such as `include_bytes!(..)`, or a [`Blob`] already shared.
pub trait FontBytes {
    fn into_blob(self) -> Blob;
}

impl FontBytes for Blob {
    fn into_blob(self) -> Blob {
        self
    }
}

impl FontBytes for Arc<Vec<u8>> {
    fn into_blob(self) -> Blob {
        self
    }
}

impl FontBytes for Vec<u8> {
    fn into_blob(self) -> Blob {
        Arc::new(self)
    }
}

impl FontBytes for &'static [u8] {
    fn into_blob(self) -> Blob {
        Arc::new(self)
    }
}

impl<const N: usize> FontBytes for &'static [u8; N] {
    fn into_blob(self) -> Blob {
        Arc::new(self.as_slice())
    }
}

/// One face of a font file, to add to a family with [`super::add`] or
/// [`super::set_family`].
///
/// Its weight and style are read from the file; a variable face with a `wght` axis
/// draws every weight on the axis.
///
/// ```no_run
/// # fn f(ctx: &egui::Context, cjk: Vec<u8>) -> anyhow::Result<()> {
/// use egui_component::font::{self, FontFace};
/// font::add(ctx, "Noto Sans SC", FontFace::new(cjk).index(2).y_offset(-0.07))?;
/// # Ok(()) }
/// ```
#[derive(Clone)]
#[must_use]
pub struct FontFace {
    pub(super) data: Blob,
    pub(super) index: u32,
    pub(super) y_offset: f32,
    pub(super) weight: Option<FontWeight>,
    pub(super) italic: Option<bool>,
}

impl FontFace {
    /// The first face of `data`; see [`Self::index`] for the others of a collection.
    pub fn new(data: impl FontBytes) -> Self {
        Self {
            data: data.into_blob(),
            index: 0,
            y_offset: 0.0,
            weight: None,
            italic: None,
        }
    }

    /// Which face of a collection (`.ttc`/`.otc`) to use; `0` by default.
    pub fn index(mut self, index: u32) -> Self {
        self.index = index;
        self
    }

    /// Shifts the glyphs down by `factor` times the font size, or up when negative, as
    /// egui's [`egui::FontTweak::y_offset_factor`]. Only the drawing moves: line heights
    /// and layout stay the same.
    ///
    /// egui centers a line's whole box (ascent to descent), so a font whose ascent leaves
    /// much more room above its letters than its descent leaves below draws them low next
    /// to icons and other fonts. Noto Sans CJK is one: about `-0.07` centers its capitals.
    pub fn y_offset(mut self, factor: f32) -> Self {
        self.y_offset = factor;
        self
    }

    /// The weight to file the face under, for a file that declares the wrong one.
    pub fn weight(mut self, weight: FontWeight) -> Self {
        self.weight = Some(weight);
        self
    }

    /// Whether the face is italic, for a file that declares it wrong.
    pub fn italic(mut self, italic: bool) -> Self {
        self.italic = Some(italic);
        self
    }

    /// The first face of the font file at the absolute `path`, read once.
    /// Not on the web: there, pass the bytes to [`Self::new`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_path(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        Ok(Self::new(read_file(path.as_ref())?))
    }

    /// Every face of the first of `families` installed on this computer, for
    /// [`super::set_family`]; the best match for them, or a sans-serif face, when none is
    /// installed as a whole family. Faces of one file share its bytes.
    /// Not on the web: there, pass the bytes to [`Self::new`].
    #[cfg(not(target_arch = "wasm32"))]
    pub fn system(families: &[&str]) -> anyhow::Result<Vec<Self>> {
        system_faces(families)
    }

    /// The file's bytes, shared rather than copied: give them to another face of the
    /// same collection.
    pub fn data(&self) -> Blob {
        self.data.clone()
    }

    /// The same file, face and settings.
    pub(super) fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.data, &other.data)
            && self.index == other.index
            && self.y_offset == other.y_offset
            && self.weight == other.weight
            && self.italic == other.italic
    }

    /// Reads the face: its weight, style and the egui font data for each weight it draws.
    pub(super) fn prepare(&self) -> anyhow::Result<Prepared> {
        let bytes = (*self.data).as_ref();
        anyhow::ensure!(
            bytes.len() <= MAX_FONT_FILE_SIZE,
            "Font file is too large (>50MB)"
        );
        let parsed = ttf_parser::Face::parse(bytes, self.index)
            .map_err(|e| anyhow::anyhow!("Failed to parse font: {e}"))?;
        let weights = parsed
            .variation_axes()
            .into_iter()
            .find(|axis| axis.tag == ttf_parser::Tag::from_bytes(b"wght"))
            .and_then(|axis| {
                // Only the named weights inside the axis are drawn.
                let inside = |w: &FontWeight| {
                    (axis.min_value..=axis.max_value).contains(&f32::from(w.numeric()))
                };
                let lightest = FontWeight::ALL.into_iter().find(inside)?;
                let boldest = FontWeight::ALL.into_iter().rev().find(inside)?;
                Some((lightest, boldest))
            });
        let weight = self
            .weight
            .unwrap_or_else(|| FontWeight::from_numeric(parsed.weight().to_number()));
        let italic = self.italic.unwrap_or_else(|| parsed.is_italic());
        let mut base = egui::FontData::from_blob(self.data.clone(), self.index);
        base.tweak.y_offset_factor += self.y_offset;
        let instances = match weights {
            None => vec![(weight, base)],
            Some((lightest, boldest)) => FontWeight::ALL
                .into_iter()
                .filter(|w| (lightest..=boldest).contains(w))
                .map(|w| {
                    let mut data = base.clone();
                    data.tweak.coords.push(b"wght", f32::from(w.numeric()));
                    (w, data)
                })
                .collect(),
        };
        Ok(Prepared {
            weight,
            italic,
            variable: weights.is_some(),
            instances,
        })
    }
}

/// What reading a [`FontFace`] found.
pub(super) struct Prepared {
    /// The weight it is filed under: the one it declares, for a variable face too.
    pub weight: FontWeight,
    pub italic: bool,
    pub variable: bool,
    /// One per weight it draws; a variable face's set `wght` and share its bytes.
    pub instances: Vec<(FontWeight, egui::FontData)>,
}

/// The weight and style a font in egui's table declares, for one the app added itself.
pub(super) fn declared(data: &egui::FontData) -> (FontWeight, bool) {
    ttf_parser::Face::parse((*data.font).as_ref(), data.index)
        .map(|face| {
            (
                FontWeight::from_numeric(face.weight().to_number()),
                face.is_italic(),
            )
        })
        .unwrap_or((FontWeight::Regular, false))
}

#[cfg(not(target_arch = "wasm32"))]
fn read_file(path: &Path) -> anyhow::Result<Blob> {
    anyhow::ensure!(
        path.is_absolute(),
        "Font path must be absolute: {}",
        path.display()
    );
    let mut file = File::open(path)?;
    anyhow::ensure!(
        file.metadata()?.len() <= MAX_FONT_FILE_SIZE as u64,
        "Font file is too large (>50MB)"
    );
    let mut data = Vec::new();
    file.read_to_end(&mut data)?;
    Ok(Arc::new(data))
}

#[cfg(not(target_arch = "wasm32"))]
fn system_faces(families: &[&str]) -> anyhow::Result<Vec<FontFace>> {
    use font_kit::{
        family_name::FamilyName, handle::Handle, properties::Properties, source::SystemSource,
    };

    let source = SystemSource::new();
    // Faces of one collection file share its bytes.
    let mut files: std::collections::HashMap<std::path::PathBuf, Blob> = Default::default();
    let mut face = |handle: &Handle| -> anyhow::Result<FontFace> {
        let face = match handle {
            Handle::Path { path, font_index } => {
                let data = match files.get(path) {
                    Some(data) => data.clone(),
                    None => {
                        let data = read_file(path)?;
                        files.insert(path.clone(), data.clone());
                        data
                    }
                };
                FontFace::new(data).index(*font_index)
            }
            Handle::Memory { bytes, font_index } => {
                FontFace::new(bytes.to_vec()).index(*font_index)
            }
        };
        face.prepare()?;
        Ok(face)
    };

    for &name in families {
        let Ok(family) = source.select_family_by_name(name) else {
            continue;
        };
        let faces: Vec<_> = family
            .fonts()
            .iter()
            .filter_map(|handle| {
                face(handle)
                    .inspect_err(|e| tracing::warn!("Skipping a font face in '{name}': {e}"))
                    .ok()
            })
            .collect();
        if !faces.is_empty() {
            return Ok(faces);
        }
    }

    tracing::warn!("None of {families:?} is installed as a family; using the best match");
    let mut names: Vec<FamilyName> = families
        .iter()
        .map(|&f| FamilyName::Title(f.to_string()))
        .collect();
    names.push(FamilyName::SansSerif);
    let handle = source
        .select_best_match(&names, &Properties::new())
        .map_err(|e| anyhow::anyhow!("Failed to find any suitable system font: {e}"))?;
    Ok(vec![face(&handle)?])
}
